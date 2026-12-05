use crate::error::{Error, Result};
use crate::schema::normalize;
use crate::tdarr::format::json_text;
use reqwest::{redirect, Method, Response};
use serde::Deserialize;
use serde_json::{json, Map, Value};
use std::sync::OnceLock;
use std::time::Duration;

pub struct TdarrClient {
    pub base_url: String,
    pub api_key: String,
    pub timeout_ms: u64,
    http: OnceLock<reqwest::Client>,
}

pub struct CrudRequest<'a> {
    pub collection: &'a str,
    pub mode: &'a str,
    pub doc_id: Option<&'a str>,
}

fn parse_json(text: &str) -> Option<Value> {
    let mut de = serde_json::Deserializer::from_str(text);
    de.disable_recursion_limit();
    let value = Value::deserialize(&mut de).ok()?;
    de.end().ok()?;
    Some(value)
}

impl TdarrClient {
    pub fn new(base_url: &str, api_key: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key: api_key.to_string(),
            timeout_ms: 60000,
            http: OnceLock::new(),
        }
    }

    pub fn with_timeout_ms(mut self, ms: u64) -> Self {
        self.timeout_ms = ms;
        self
    }

    fn http(&self) -> &reqwest::Client {
        self.http.get_or_init(|| {
            #[allow(deprecated)]
            let _ = rustls::crypto::ring::default_provider().install_default();
            reqwest::Client::builder()
                .redirect(redirect::Policy::none())
                .build()
                .expect("http client")
        })
    }

    fn timed_out(&self) -> Error {
        Error::new(format!(
            "Tdarr request timed out after {}ms",
            self.timeout_ms
        ))
    }

    async fn request(&self, method: Method, path: &str, body: Option<String>) -> Result<Response> {
        let url = format!("{}{}", self.base_url, path);
        url::Url::parse(&url)
            .map_err(|_| Error::named("TypeError", format!("Failed to parse URL from {url}")))?;
        let mut req = self
            .http()
            .request(method, &url)
            .timeout(Duration::from_millis(self.timeout_ms))
            .header("Accept", "application/json");
        if !self.api_key.is_empty() {
            req = req.header("x-api-key", &self.api_key);
        }
        if let Some(b) = body {
            req = req.header("Content-Type", "application/json").body(b);
        }
        let res = req.send().await.map_err(|e| {
            if e.is_timeout() {
                self.timed_out()
            } else {
                Error::named("TypeError", "fetch failed")
            }
        })?;
        let status = res.status();
        if matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308)
            && res.headers().contains_key("location")
        {
            return Err(Error::named("TypeError", "fetch failed"));
        }
        if !status.is_success() {
            let reason = res
                .extensions()
                .get::<hyper::ext::ReasonPhrase>()
                .map(|r| String::from_utf8_lossy(r.as_bytes()).into_owned())
                .or_else(|| status.canonical_reason().map(str::to_string))
                .unwrap_or_default();
            let text = self.text(res).await?;
            return Err(Error::new(format!(
                "{} {}: {}",
                status.as_u16(),
                reason,
                text
            )));
        }
        Ok(res)
    }

    async fn text(&self, res: Response) -> Result<String> {
        let bytes = res.bytes().await.map_err(|e| {
            if e.is_timeout() {
                Error::named("TimeoutError", "The operation was aborted due to timeout")
            } else {
                Error::named("TypeError", "terminated")
            }
        })?;
        let text = String::from_utf8_lossy(&bytes);
        Ok(text.strip_prefix('\u{feff}').unwrap_or(&text).to_string())
    }

    async fn fetch(&self, method: Method, path: &str, body: Option<String>) -> Result<Value> {
        let res = self.request(method, path, body).await?;
        if res.status().as_u16() == 204 {
            return Ok(json!({"success": true}));
        }
        let content_type = res
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_string();
        let text = self.text(res).await?;
        if text.is_empty() {
            return Ok(json!({"success": true}));
        }
        if !content_type.contains("application/json") {
            return Ok(Value::String(text));
        }
        match parse_json(&text) {
            Some(v) => Ok(normalize(&v)),
            None => Ok(Value::String(text)),
        }
    }

    pub async fn fetch_text(&self, path: &str) -> Result<String> {
        let res = self.request(Method::GET, path, None).await?;
        self.text(res).await
    }

    pub async fn get(&self, path: &str) -> Result<Value> {
        self.fetch(Method::GET, path, None).await
    }

    pub async fn post(&self, path: &str, body: Option<Value>) -> Result<Value> {
        let body = body.map(|b| json_text(&b));
        self.fetch(Method::POST, path, body).await
    }

    pub async fn cruddb(&self, req: CrudRequest<'_>) -> Result<Value> {
        let mut data = Map::new();
        data.insert("collection".into(), json!(req.collection));
        data.insert("mode".into(), json!(req.mode));
        if let Some(id) = req.doc_id {
            data.insert("docID".into(), json!(id));
        }
        self.post("/api/v2/cruddb", Some(json!({ "data": data })))
            .await
    }
}
