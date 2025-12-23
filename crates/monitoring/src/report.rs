use node_monitor_common::{Report, NodeMonitorError};
use node_monitor_node::Node;

pub struct ReportGenerator;

impl ReportGenerator {
    pub async fn generate(
        _nodes: &[&dyn Node],
        _interesting_blocks: Vec<u64>,
        _chain_name: Option<String>,
    ) -> Result<Report, NodeMonitorError> {
        todo!()
    }
    
    pub async fn write_to_file(_report: &Report, _path: &str) -> Result<(), NodeMonitorError> {
        todo!()
    }
}
