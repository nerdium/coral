use tonic::transport::Channel;

use crate::layered::{
    layered_router_client::LayeredRouterClient, layered_router_server::LayeredRouter,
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
        let mut layer = request.into_inner();

        println!("Request: {:?}", layer);

        if let Some(client) = &self.router_client {
            let mut client = client.clone();

            if let Some(next_layer_boxed) = layer.next_layer.take() {
                let next_layer = *next_layer_boxed;

                let response = client
                    .route(tonic::Request::new(next_layer))
                    .await?
                    .into_inner();

                // append response text to current layer
                layer.text.push_str(response.message.as_str());

                return Ok(tonic::Response::new(RouteResult {
                    message: layer.text,
                }));
            }
        }

        Ok(tonic::Response::new(RouteResult {
            message: layer.text,
        }))
    }
}
