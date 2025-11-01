pub mod control;
pub mod discovery;

use shared::{
    control::controller_server::ControllerServer,
    layered::{LayeredRouterService, layered_router_server::LayeredRouterServer},
};
use tonic::transport::Server;

use crate::{control::RootService, discovery::DiscoveryServer};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let router_service = LayeredRouterService::empty();
    let root_service = RootService::default();

    let server_addr = "[::1]:50051";

    let mut discovery_server = DiscoveryServer::new(server_addr.into(), 50052);
    tokio::spawn(async move {
        let _ = discovery_server.host("0.0.0.0:9999").await;
    });

    Server::builder()
        .add_service(LayeredRouterServer::new(router_service))
        .add_service(ControllerServer::new(root_service))
        .serve(server_addr.parse()?)
        .await?;

    Ok(())
}
