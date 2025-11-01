use std::time::Duration;

use thiserror::Error;
use tokio::net::UdpSocket;

const DISCOVERY_MESSAGE: &str = "DISCOVER";
const BROADCAST_ADDRESS: &str = "255.255.255.255:9999";

pub struct DiscoveryResult {
    pub server_address: String,
    pub client_port: u32,
}

pub async fn discover_controller() -> Result<DiscoveryResult, DiscoveryError> {
    // bind to any port
    let socket = UdpSocket::bind("0.0.0.0:0").await?;

    socket.set_broadcast(true)?;
    socket
        .send_to(DISCOVERY_MESSAGE.as_bytes(), BROADCAST_ADDRESS)
        .await?;

    let mut buf = [0u8; 1024];
    let timeout_duration = Duration::from_millis(500);

    let response = tokio::time::timeout(timeout_duration, socket.recv_from(&mut buf)).await?;
    let (len, _) = response?;

    let message = String::from_utf8_lossy(&buf[..len]).into_owned();

    let mut iter = message.split_whitespace();
    let server_address = iter.next().unwrap().into();
    let client_port = iter.next().unwrap().parse::<u32>().unwrap();

    Ok(DiscoveryResult {
        server_address,
        client_port,
    })
}

#[derive(Error, Debug)]
pub enum DiscoveryError {
    #[error("Socket error: {0}")]
    SocketError(#[from] std::io::Error),
    #[error("Discovery timed out")]
    Timeout(#[from] tokio::time::error::Elapsed),
}
