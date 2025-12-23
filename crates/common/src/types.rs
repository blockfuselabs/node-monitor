use ethrex_common::H256;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockInfo {
    pub number: u64,
    pub hash: H256,
    pub parent_hash: H256,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NodeStatus {
    Ok,
    Unreachable,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Report {
    pub cols: Vec<ClientJson>,
    pub rows: std::collections::HashMap<u64, Vec<String>>,
    pub numbers: Vec<u64>,
    pub hashes: Vec<H256>,
    pub chain: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientJson {
    pub version: String,
    pub name: String,
    pub status: NodeStatus,
    pub last_progress: i64,
    pub vulnerabilities: Option<Vec<String>>,
}
