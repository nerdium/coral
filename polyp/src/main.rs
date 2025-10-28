use shared::greeter::{HelloRequest, greeter_client::GreeterClient};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "http://[::1]:50051";
    let mut client = GreeterClient::connect(addr).await?;

    let response = client
        .say_hello(HelloRequest {
            name: String::from("ben"),
        })
        .await?;

    println!("Response: {}", response.into_inner().message);

    Ok(())
}
