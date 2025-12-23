use node_monitor_common::{Config, NodeMonitorError};

pub struct NodeMonitor;

impl NodeMonitor {
    pub async fn new(_config: Config) -> Result<Self, NodeMonitorError> {
        todo!()
    }
    
    pub async fn start(&mut self) -> Result<(), NodeMonitorError> {
        todo!()
    }
}
