use axum::{Json, http::StatusCode};
use node_monitor_common::Report;

pub async fn get_report() -> Result<Json<Report>, StatusCode> {
    todo!()
}
