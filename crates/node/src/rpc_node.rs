use async_trait::async_trait;
use ethrex_common::H256;
use node_monitor_common::{BlockInfo, NodeMonitorError, NodeStatus};

use crate::traits::Node;

pub struct RpcNode;

#[async_trait]
impl Node for RpcNode {
    async fn version(&self) -> Result<String, NodeMonitorError> {
        todo!()
    }
    
    fn name(&self) -> &str {
        todo!()
    }
    
    fn status(&self) -> NodeStatus {
        todo!()
    }
    
    fn set_status(&mut self, _status: NodeStatus) {
        todo!()
    }
    
    async fn update_latest(&mut self) -> Result<(), NodeMonitorError> {
        todo!()
    }
    
    async fn block_at(&self, _num: u64, _force: bool) -> Result<Option<BlockInfo>, NodeMonitorError> {
        todo!()
    }
    
    async fn hash_at(&self, _num: u64, _force: bool) -> Result<H256, NodeMonitorError> {
        todo!()
    }
    
    fn head_num(&self) -> u64 {
        todo!()
    }
    
    fn last_progress(&self) -> i64 {
        todo!()
    }
}
