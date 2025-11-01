use std::{collections::HashMap, sync::Arc};

use shared::control::{Clients, ConnectRequest, ConnectResult, controller_server::Controller};
use tokio::sync::Mutex;

#[derive(Debug, Default)]
pub struct RootService {
    controller_state: Arc<Mutex<ControllerState>>,
}

#[derive(Debug, Default)]
struct ControllerState {
    pub clients: Vec<String>,
}

impl RootService {
    // pub fn new() -> Self {
    //     let controller_state = ControllerState {
    //         clients: Vec::new(),
    //     };

    //     Self {
    //         controller_state: Arc::new(Mutex::new(controller_state)),
    //     }
    // }
}

#[tonic::async_trait]
impl Controller for RootService {
    async fn connect_router(
        &self,
        request: tonic::Request<ConnectRequest>,
    ) -> tonic::Result<tonic::Response<ConnectResult>> {
        let request = request.into_inner();

        let mut controller_state = self.controller_state.lock().await;

        if controller_state.clients.contains(&request.service_address) {
            return Ok(tonic::Response::new(ConnectResult {
                success: false,
                message: String::from("service address in use"),
                clients: None,
            }));
        }

        // add router to client list
        controller_state.clients.push(request.service_address);

        let clients = Clients {
            addresses: controller_state.clients.clone(),
        };
        drop(controller_state);

        Ok(tonic::Response::new(ConnectResult {
            success: true,
            message: String::new(),
            clients: Some(clients),
        }))
    }
}
