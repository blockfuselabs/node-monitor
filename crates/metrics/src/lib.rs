#[cfg(feature = "influxdb")]
mod influxdb_reporter;

#[cfg(feature = "influxdb")]
pub use influxdb_reporter::InfluxDBReporter;

// Placeholder for when metrics feature is disabled
#[cfg(not(feature = "influxdb"))]
pub struct InfluxDBReporter;

#[cfg(not(feature = "influxdb"))]
impl InfluxDBReporter {
    pub fn new(_config: node_monitor_common::config::MetricsConfig) -> Self {
        Self
    }
}
