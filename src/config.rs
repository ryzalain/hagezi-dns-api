use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub hagezi: HageziConfig,
    pub cache: CacheConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub cors_origins: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HageziConfig {
    pub base_url: String,
    pub cdn_urls: Vec<String>,
    pub update_interval: u64, // in seconds
    pub timeout: u64,         // in seconds
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub enabled: bool,
    pub ttl: u64,        // in seconds
    pub max_size: usize, // max number of cached items
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "0.0.0.0".to_string(),
                port: 3000,
                cors_origins: vec!["*".to_string()],
            },
            hagezi: HageziConfig {
                base_url: "https://cdn.jsdelivr.net/gh/hagezi/dns-blocklists@latest".to_string(),
                cdn_urls: vec![
                    "https://cdn.jsdelivr.net/gh/hagezi/dns-blocklists@latest".to_string(),
                    "https://gitlab.com/hagezi/mirror/-/raw/main/dns-blocklists".to_string(),
                    "https://codeberg.org/hagezi/mirror2/raw/branch/main/dns-blocklists".to_string(),
                ],
                update_interval: 3600, // 1 hour
                timeout: 30,
            },
            cache: CacheConfig {
                enabled: true,
                ttl: 3600, // 1 hour
                max_size: 100,
            },
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self, config::ConfigError> {
        let settings = config::Config::builder()
            .add_source(config::Config::try_from(&AppConfig::default())?)
            .add_source(config::File::with_name("config").required(false))
            .add_source(config::Environment::with_prefix("HAGEZI"))
            .build()?;

        settings.try_deserialize()
    }
    
    pub fn get_blocklist_url(&self, format: &str, filename: &str) -> Vec<String> {
        self.hagezi.cdn_urls
            .iter()
            .map(|base| format!("{}/{}/{}", base, format, filename))
            .collect()
    }
}