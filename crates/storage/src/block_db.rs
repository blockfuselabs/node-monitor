use ethrex_common::{types::BlockHeader, H256};
use node_monitor_common::NodeMonitorError;

pub struct BlockDB;

impl BlockDB {
    pub fn new<P: AsRef<std::path::Path>>(_path: P) -> Result<Self, NodeMonitorError> {
        todo!()
    }
    
    pub fn add(&self, _hash: H256, _header: &BlockHeader) -> Result<(), NodeMonitorError> {
        todo!()
    }
    
    pub fn get(&self, _hash: &H256) -> Result<Option<BlockHeader>, NodeMonitorError> {
        todo!()
    }
}
