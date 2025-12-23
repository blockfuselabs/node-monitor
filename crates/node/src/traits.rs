use async_trait::async_trait;
use ethrex_common::H256;
use node_monitor_common::{BlockInfo, NodeStatus, NodeMonitorError};

#[async_trait]
pub trait Node: Send + Sync {
    async fn version(&self) -> Result<String, NodeMonitorError>;
    fn name(&self) -> &str;
    fn status(&self) -> NodeStatus;
    fn set_status(&mut self, status: NodeStatus);
    async fn update_latest(&mut self) -> Result<(), NodeMonitorError>;
    async fn block_at(&self, num: u64, force: bool) -> Result<Option<BlockInfo>, NodeMonitorError>;
    async fn hash_at(&self, num: u64, force: bool) -> Result<H256, NodeMonitorError>;
    fn head_num(&self) -> u64;
    fn last_progress(&self) -> i64;
}
