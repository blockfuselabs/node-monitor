use node_monitor_common::{config::MetricsConfig, NodeMonitorError};

pub struct InfluxDBReporter;

impl InfluxDBReporter {
    pub fn new(_config: MetricsConfig) -> Self {
        Self
    }
    
    pub async fn report_gauge(
        &self,
        _name: &str,
        _value: i64,
        _tags: &[(&str, &str)],
    ) -> Result<(), NodeMonitorError> {
        todo!()
    }
}
