use tokio::net::{ToSocketAddrs, UdpSocket};

pub struct DiscoveryServer {
    controller_address: String,
    next_port: u32,
}

impl DiscoveryServer {
    pub fn new(controller_address: String, next_port: u32) -> Self {
        Self {
            controller_address,
            next_port,
        }
    }

    pub async fn host(
        &mut self,
        bind_address: impl ToSocketAddrs,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let socket = UdpSocket::bind(bind_address).await?;
        let mut buf = [0u8; 1024];

        loop {
            let (len, addr) = socket.recv_from(&mut buf).await?;
            let msg = String::from_utf8_lossy(&buf[..len]);
            let msg = msg.trim();

            if msg == "DISCOVER" {
                println!("Sending server address to {}", addr);

                let send_msg = format!("{} {}", self.controller_address, self.next_port);
                self.next_port += 1;

                socket.send_to(send_msg.as_bytes(), addr).await?;
            }
        }
    }
}
