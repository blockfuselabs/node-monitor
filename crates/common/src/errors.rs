use thiserror::Error;

#[derive(Error, Debug)]
pub enum NodeMonitorError {
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    #[error("Node error: {0}")]
    NodeError(String),
    
    #[error("Storage error: {0}")]
    StorageError(String),
    
    #[error("RPC error: {0}")]
    RpcError(String),
    
    #[error("Network error: {0}")]
    NetworkError(String),
    
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}
