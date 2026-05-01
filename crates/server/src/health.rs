use std::net::SocketAddr;

use tonic::transport::Server;
use tonic_health::pb::health_server::HealthServer;
use tonic_health::server::health_reporter;
use tracing::info;

pub async fn serve_health(port: u16) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let (mut health_reporter, health_service) = health_reporter();

    // Set the overall server status to SERVING
    health_reporter
        .set_service_status("", tonic_health::ServingStatus::Serving)
        .await;

    let addr: SocketAddr = format!("0.0.0.0:{}", port).parse()?;
    info!(port = port, "Starting gRPC health check server (status: SERVING)");

    Server::builder()
        .add_service(health_service)
        .serve(addr)
        .await?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serve_health_function_exists_and_is_callable() {
        let _ = serve_health as fn(u16) -> _;
    }
}
