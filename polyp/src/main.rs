pub mod discovery;

use std::result;

use shared::{
    control::{ConnectRequest, controller_client::ControllerClient},
    layered::{LayeredRouterService, layered_router_server::LayeredRouterServer},
};
use tonic::transport::Server;

use crate::discovery::discover_controller;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let port = args.get(1).unwrap();

    let service_address = format!("[::1]:{}", port);

    let result = discover_controller().await?;

    println!("Controller: {}", result.server_address);

    // TODO: create channel externally and share among clients

    // let client_addr = "http://[::1]:50051";
    // let router_client = LayeredRouterClient::connect(client_addr).await?;
    // let router_service = LayeredRouterService::new(router_client);

    let controller_addr = "http://[::1]:50051";
    let mut controller_client = ControllerClient::connect(controller_addr).await?;

    let response = controller_client
        .connect_router(ConnectRequest {
            service_address: service_address.clone(),
        })
        .await?
        .into_inner();

    let router_service = LayeredRouterService::empty();

    println!("Starting server with address: {}", service_address);

    Server::builder()
        .add_service(LayeredRouterServer::new(router_service))
        .serve(service_address.parse()?)
        .await?;

    Ok(())
}
