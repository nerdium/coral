use shared::layered::{LayeredRouterService, layered_router_server::LayeredRouterServer};
use tonic::transport::Server;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let router_service = LayeredRouterService::empty();

    let server_addr = "[::1]:50052";
    Server::builder()
        .add_service(LayeredRouterServer::new(router_service))
        .serve(server_addr.parse()?)
        .await?;

    Ok(())
}
