#![allow(dead_code)]
use serde_json::{json, Value};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use tdarr_mcp::registry::{Ctx, CtxInner, Outcome, Registry};
use tdarr_mcp::tdarr::client::TdarrClient;
use wiremock::matchers::any;
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

pub type Reply = (u16, String, &'static str);

pub struct Script(Arc<Mutex<VecDeque<Reply>>>);

impl Respond for Script {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        match self.0.lock().unwrap().pop_front() {
            Some((status, body, content_type)) => {
                ResponseTemplate::new(status).set_body_raw(body.into_bytes(), content_type)
            }
            None => ResponseTemplate::new(599).set_body_string("unscripted request"),
        }
    }
}

pub fn json_reply(body: Value) -> Reply {
    (200, body.to_string(), "application/json")
}

pub fn text_reply(body: &str) -> Reply {
    (200, body.to_string(), "text/plain")
}

pub fn error_reply(code: u16, body: &str) -> Reply {
    (code, body.to_string(), "text/plain")
}

pub struct Env {
    pub server: MockServer,
    pub registry: Registry,
}

pub fn ctx_for(server: &MockServer, destructive: bool) -> Ctx {
    Ctx::new(CtxInner {
        client: TdarrClient::new(&server.uri(), "tapi_testkey"),
        allow_destructive: destructive,
    })
}

pub async fn env(register: fn(&mut Registry), destructive: bool) -> Env {
    let server = MockServer::start().await;
    let mut registry = Registry::new(ctx_for(&server, destructive));
    register(&mut registry);
    Env { server, registry }
}

pub async fn default_env(register: fn(&mut Registry)) -> Env {
    env(register, true).await
}

pub fn names(register: fn(&mut Registry), destructive: bool) -> Vec<&'static str> {
    let ctx = Ctx::new(CtxInner {
        client: TdarrClient::new("http://tdarr.local:8265", "tapi_testkey"),
        allow_destructive: destructive,
    });
    let mut registry = Registry::new(ctx);
    register(&mut registry);
    registry.names()
}

impl Env {
    pub async fn script(&self, replies: Vec<Reply>) {
        Mock::given(any())
            .respond_with(Script(Arc::new(Mutex::new(replies.into()))))
            .mount(&self.server)
            .await;
    }

    pub async fn call(&self, name: &str, args: Value) -> Outcome {
        let Some(log) = std::env::var_os("TDARR_ENDPOINT_LOG") else {
            return self.registry.call(name, args.as_object().cloned()).await;
        };
        let before = self.requests().await.len();
        let outcome = self.registry.call(name, args.as_object().cloned()).await;
        let mut lines = String::new();
        for r in &self.requests().await[before..] {
            let query = r.url.query().unwrap_or("");
            let body = std::str::from_utf8(&r.body)
                .ok()
                .and_then(|b| serde_json::from_str::<Value>(b).ok())
                .map(|v| v.to_string())
                .unwrap_or_default();
            lines += &format!("{name}\t{}\t{}\t{query}\t{body}\n", r.method, r.url.path());
        }
        append(&log, &lines);
        outcome
    }

    pub async fn requests(&self) -> Vec<Request> {
        self.server.received_requests().await.unwrap()
    }

    pub async fn count(&self) -> usize {
        self.requests().await.len()
    }

    pub async fn url(&self, index: usize) -> String {
        let r = &self.requests().await[index];
        match r.url.query() {
            Some(q) => format!("{}?{q}", r.url.path()),
            None => r.url.path().to_string(),
        }
    }

    pub async fn method(&self, index: usize) -> String {
        self.requests().await[index].method.to_string()
    }

    pub async fn body(&self, index: usize) -> Value {
        serde_json::from_slice(&self.requests().await[index].body).unwrap()
    }

    pub async fn raw_body(&self, index: usize) -> Vec<u8> {
        self.requests().await[index].body.clone()
    }
}

pub fn parsed(outcome: &Outcome) -> Value {
    serde_json::from_str(&outcome.text).unwrap_or(json!(null))
}

fn append(log: &std::ffi::OsStr, lines: &str) {
    use std::io::Write;
    if let Some(dir) = std::path::Path::new(log).parent() {
        std::fs::create_dir_all(dir).unwrap();
    }
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .unwrap()
        .write_all(lines.as_bytes())
        .unwrap();
}

pub fn log_tools(names: &[String]) {
    if let Some(log) = std::env::var_os("TDARR_ENDPOINT_LOG") {
        let lines: String = names.iter().map(|n| format!("{n}\t\t\t\t\n")).collect();
        append(&log, &lines);
    }
}
