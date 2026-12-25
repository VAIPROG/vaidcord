#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    pub token: String,
    pub api_version: String,
    pub base_url: String,
    pub proxy_url: Option<String>,
}

impl Config {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: token.into(),
            api_version: "10".to_string(),
            base_url: "https://discord.com/api".to_string(),
            proxy_url: None,
        }
    }

    pub fn with_proxy_url(mut self, proxy_url: impl Into<String>) -> Self {
        self.proxy_url = Some(proxy_url.into());
        self
    }
}

impl Config {
    /// Explicit REST target. MOCK always discards production credentials.
    pub fn for_mode(mode: &str, token: &str) -> Result<Self, &'static str> {
        match mode {
            "MOCK" => {
                let mut config = Self::new("local");
                config.base_url = "http://127.0.0.1:18081/api".into();
                Ok(config)
            }
            "PROD" if !token.trim().is_empty() => Ok(Self::new(token)),
            _ => Err("expected MOCK or PROD with a token"),
        }
    }
}

#[test]
fn mock_mode_discards_token() {
    assert_eq!(Config::for_mode("MOCK", "secret").unwrap().token, "local");
    assert!(Config::for_mode("PROD", "").is_err());
    assert!(Config::for_mode("typo", "secret").is_err());
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("api_version", &self.api_version)
            .field("has_proxy", &self.proxy_url.is_some())
            .finish_non_exhaustive()
    }
}
