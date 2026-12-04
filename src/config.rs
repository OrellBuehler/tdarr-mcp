#[derive(Clone, Debug, Default)]
pub struct Config {
    pub base_url: String,
    pub api_key: String,
    pub allow_destructive: bool,
}

pub fn js_trim(value: &str) -> &str {
    value.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.filter(|v| !v.is_empty())
}

pub fn normalize_base_url(url: &str) -> String {
    let lower = url.to_ascii_lowercase();
    let with_scheme = if lower.starts_with("http://") || lower.starts_with("https://") {
        url.to_string()
    } else {
        format!("http://{url}")
    };
    with_scheme.trim_end_matches('/').to_string()
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        Self::from_lookup(|k| std::env::var(k).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let raw = non_empty(get("TDARR_URL"))
            .or_else(|| non_empty(get("TDARR_SERVER")))
            .unwrap_or_default();
        let raw = js_trim(&raw).to_string();
        let api_key = js_trim(&get("TDARR_API_KEY").unwrap_or_default()).to_string();
        let flag = get("TDARR_ALLOW_DESTRUCTIVE").unwrap_or_default();
        let flag = js_trim(&flag);
        let allow_destructive = flag == "1" || flag.eq_ignore_ascii_case("true");

        if raw.is_empty() {
            return Err("TDARR_URL (or TDARR_SERVER) environment variable is required, e.g. http://tdarr.local:8265. Set TDARR_API_KEY as well if the server runs with auth enabled (Tools > API Keys).".into());
        }

        Ok(Self {
            base_url: normalize_base_url(&raw),
            api_key,
            allow_destructive,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn lookup(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let map: HashMap<String, String> = pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        move |k| map.get(k).cloned()
    }

    #[test]
    fn normalizes_the_url_and_carries_the_api_key() {
        let c = Config::from_lookup(lookup(&[
            ("TDARR_URL", "https://tdarr.example.com:8265/"),
            ("TDARR_API_KEY", "tapi_abc"),
        ]))
        .unwrap();
        assert_eq!(c.base_url, "https://tdarr.example.com:8265");
        assert_eq!(c.api_key, "tapi_abc");
    }

    #[test]
    fn accepts_tdarr_server_and_prepends_http_when_the_scheme_is_missing() {
        let c = Config::from_lookup(lookup(&[
            ("TDARR_URL", ""),
            ("TDARR_SERVER", "tdarr.local:8265"),
            ("TDARR_API_KEY", ""),
        ]))
        .unwrap();
        assert_eq!(c.base_url, "http://tdarr.local:8265");
    }

    #[test]
    fn allows_an_empty_api_key_since_tdarr_auth_is_optional() {
        let c = Config::from_lookup(lookup(&[
            ("TDARR_URL", "http://tdarr.local:8265"),
            ("TDARR_API_KEY", ""),
        ]))
        .unwrap();
        assert_eq!(c.api_key, "");
    }

    #[test]
    fn keeps_destructive_tools_off_unless_the_flag_is_truthy() {
        for value in ["", "false", "0", "no", "yes please"] {
            let c = Config::from_lookup(lookup(&[
                ("TDARR_URL", "http://tdarr.local:8265"),
                ("TDARR_ALLOW_DESTRUCTIVE", value),
            ]))
            .unwrap();
            assert!(!c.allow_destructive, "{value}");
        }
    }

    #[test]
    fn enables_destructive_tools_for_true_or_1() {
        for value in ["true", "TRUE", "1", " true "] {
            let c = Config::from_lookup(lookup(&[
                ("TDARR_URL", "http://tdarr.local:8265"),
                ("TDARR_ALLOW_DESTRUCTIVE", value),
            ]))
            .unwrap();
            assert!(c.allow_destructive, "{value}");
        }
    }

    #[test]
    fn fails_when_the_url_is_missing() {
        let e =
            Config::from_lookup(lookup(&[("TDARR_URL", ""), ("TDARR_SERVER", "")])).unwrap_err();
        assert!(e.starts_with("TDARR_URL (or TDARR_SERVER) environment variable is required"));
    }
}
