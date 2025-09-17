use serde::Deserialize;

use crate::models::{Exchange, Market, Pair};

#[derive(Deserialize, Debug)]
pub struct Config {
    pub interval: u64,
    pub threads: usize,
    pub adapters: Vec<AdapterConfig>,
    pub storage: StorageConfig,
}

#[derive(Deserialize, Debug, Clone)]
pub struct AdapterConfig {
    pub exchange: Exchange,
    pub endpoint: String,
    pub market: Market,
    pub pair: Pair,
}

#[derive(Deserialize, Debug, Clone)]
pub struct StorageConfig {
    #[serde(default = "env_db_url")]
    pub url: String,
    pub batch_size: usize,
}

fn env_db_url() -> String {
    std::env::var("DATABASE_URL").expect("STORAGE_URL must be set either in config.json or in env")
}

impl Config {
    pub fn from_file(path: &str) -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_json::from_str(&content)?;
        Ok(config)
    }
}
