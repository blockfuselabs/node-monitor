use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub reload_interval: String,
    pub server_address: String,
    pub chain_name: Option<String>,
    pub clients: Vec<ClientConfig>,
    pub metrics: Option<MetricsConfig>,
    pub infura_key: Option<String>,
    pub infura_endpoint: Option<String>,
    pub alchemy_key: Option<String>,
    pub alchemy_endpoint: Option<String>,
    pub etherscan_key: Option<String>,
    pub etherscan_endpoint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientConfig {
    pub kind: String,
    pub name: String,
    pub url: Option<String>,
    pub rate_limit: Option<u32>,
    #[serde(default)]
    pub auth_headers: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsConfig {
    pub enabled: bool,
    pub endpoint: String,
    pub username: String,
    pub database: String,
    pub password: String,
    pub namespace: String,
}
