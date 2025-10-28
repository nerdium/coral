use shared::{
    greeter::{
        HelloReply, HelloRequest,
        greeter_server::{Greeter, GreeterServer},
    },
    layered::{
        LayeredRouterService, layered_router_client::LayeredRouterClient,
        layered_router_server::LayeredRouterServer,
    },
};
use tonic::{Response, transport::Server};

#[derive(Debug, Default)]
pub struct RootService;

#[tonic::async_trait]
impl Greeter for RootService {
    async fn say_hello(
        &self,
        request: tonic::Request<HelloRequest>,
    ) -> tonic::Result<tonic::Response<HelloReply>> {
        let response = HelloReply {
            message: format!("Hello {}!", request.into_inner().name),
        };

        Ok(Response::new(response))
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // let addr = "[::1]:50051".parse()?;
    // let root_service = RootService;

    // Server::builder()
    //     .add_service(GreeterServer::new(root_service))
    //     .serve(addr)
    //     .await?;

    let client_addr = "http://[::1]:50052";
    let router_client = LayeredRouterClient::connect(client_addr).await?;
    let router_service = LayeredRouterService::new(router_client);

    let server_addr = "[::1]:50051";
    Server::builder()
        .add_service(LayeredRouterServer::new(router_service))
        .serve(server_addr.parse()?)
        .await?;

    Ok(())
}
