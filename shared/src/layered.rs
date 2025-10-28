use tonic::transport::Channel;

use crate::layered::{
    layer_envelope::Payload, layered_router_client::LayeredRouterClient,
    layered_router_server::LayeredRouter,
};

tonic::include_proto!("layered");

#[derive(Debug)]
pub struct LayeredRouterService {
    router_client: Option<LayeredRouterClient<Channel>>,
}

impl LayeredRouterService {
    pub fn new(router_client: LayeredRouterClient<Channel>) -> Self {
        Self {
            router_client: Some(router_client),
        }
    }

    pub fn empty() -> Self {
        Self {
            router_client: None,
        }
    }
}

#[tonic::async_trait]
impl LayeredRouter for LayeredRouterService {
    async fn route(
        &self,
        request: tonic::Request<LayerEnvelope>,
    ) -> tonic::Result<tonic::Response<RouteResult>> {
        if let Some(client) = &self.router_client {
            let response = client
                .clone()
                .route(LayerEnvelope {
                    target: String::from("test"),
                    operation: String::from("combine"),
                    payload: Some(Payload::Final(String::from("text"))),
                })
                .await?;

            Ok(tonic::Response::new(RouteResult {
                message: String::from("teed"),
            }))
        } else {
            Ok(tonic::Response::new(RouteResult {
                message: String::from("hello"),
            }))
        }
    }
}
