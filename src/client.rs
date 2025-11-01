use std::path::Path;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tonic::transport::Channel;

pub mod file {
    tonic::include_proto!("file");
}

use file::file_service_client::FileServiceClient;
use file::{DownloadReq, FileChunk};
use tonic::Status;

use crate::file::{FileHeader, file_chunk};

async fn upload_image(
    client: &mut FileServiceClient<Channel>,
    path: impl AsRef<Path>,
) -> tonic::Result<String> {
    let mut file = tokio::fs::File::open(path.as_ref()).await?;
    let size = file.metadata().await?.len();

    let header = FileChunk {
        payload: Some(file_chunk::Payload::Header(FileHeader {
            filename: path
                .as_ref()
                .file_name()
                .unwrap()
                .to_string_lossy()
                .to_string(),
            mime: "unknown".into(),
            size,
            sha256: vec![],
        })),
    };

    let stream = async_stream::stream! {
        yield header;

        let mut buffer = vec![0u8; 64 * 1024];
        loop {
            let n = file.read(&mut buffer).await.unwrap();
            if n == 0 { break; }

            yield FileChunk { payload: Some(file_chunk::Payload::Data(buffer[..n].to_vec())) }

        }
    };

    let response = client.upload(stream).await?.into_inner();
    Ok(response.id)
}

async fn download_image(
    client: &mut FileServiceClient<Channel>,
    id: &str,
    path: impl AsRef<Path>,
) -> tonic::Result<()> {
    let request = DownloadReq { id: id.into() };
    let mut stream = client.download(request).await?.into_inner();

    // read header
    let first_chunk = stream
        .message()
        .await?
        .ok_or(Status::invalid_argument("missing file header"))?;

    let header = match first_chunk.payload {
        Some(file_chunk::Payload::Header(h)) => Ok(h),
        _ => Err(Status::invalid_argument("missing file header")),
    }?;

    let file_path = path.as_ref().join(header.filename);
    let mut file = tokio::fs::File::create(file_path).await?;

    while let Some(message) = stream.message().await? {
        let bytes = message
            .payload
            .and_then(|p| match p {
                file_chunk::Payload::Data(d) => Some(d),
                _ => None,
            })
            .expect("unexpected non-data message");

        file.write_all(&bytes).await?;
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut client = FileServiceClient::connect("http://[::1]:50051").await?;

    let file_id = upload_image(&mut client, "cat.jpg").await?;
    println!("File ID: {file_id}");

    download_image(&mut client, &file_id, "./").await?;

    Ok(())
}
