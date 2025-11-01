use sha2::{Digest, Sha256};
use tokio::{fs::File, io::AsyncWriteExt, sync::mpsc};
use tokio_stream::{StreamExt, wrappers::ReceiverStream};
use tonic::{Request, Response, Status, Streaming, transport::Server};
use uuid::Uuid;

pub mod file {
    tonic::include_proto!("file");
}

use file::file_chunk;
use file::file_service_server::{FileService, FileServiceServer};
use file::{DownloadReq, FileChunk, FileHeader, UploadAck};

#[derive(Debug, Default)]
pub struct Service {}

#[tonic::async_trait]
impl FileService for Service {
    async fn upload(
        &self,
        request: Request<Streaming<FileChunk>>,
    ) -> tonic::Result<Response<UploadAck>> {
        let mut stream = request.into_inner();

        let _header = match stream.next().await {
            Some(Ok(FileChunk {
                payload: Some(file_chunk::Payload::Header(h)),
            })) => h,
            _ => {
                return Err(Status::invalid_argument(
                    "first message must be file header",
                ));
            }
        };

        let id = Uuid::new_v4().to_string();
        let path = format!("files/{}", id);
        let mut file = File::create(&path).await.map_err(internal)?;

        let mut bytes_received = 0;
        while let Some(message) = stream.message().await? {
            if let Some(file_chunk::Payload::Data(bytes)) = message.payload {
                file.write_all(&bytes).await.map_err(internal)?;
                bytes_received += bytes.len() as u64;
            } else {
                return Err(Status::invalid_argument(
                    "file header can only be the first message",
                ));
            }
        }
        file.flush().await.map_err(internal)?;

        // TODO: verify file size and hash

        Ok(Response::new(UploadAck { id, bytes_received }))
    }

    type DownloadStream = ReceiverStream<tonic::Result<FileChunk>>;

    async fn download(
        &self,
        request: Request<DownloadReq>,
    ) -> tonic::Result<Response<Self::DownloadStream>> {
        let id = request.into_inner().id;
        let path = format!("files/{}", id);

        let mut file = std::fs::File::open(&path)?;
        let mut sha256 = Sha256::new();
        std::io::copy(&mut file, &mut sha256)?;
        let hash = sha256.finalize().to_vec();

        let data = tokio::fs::read(path).await.map_err(internal)?;
        let (tx, rx) = mpsc::channel(8);

        // send header
        let _ = tx
            .send(Ok(FileChunk {
                payload: Some(file_chunk::Payload::Header(FileHeader {
                    filename: id,
                    mime: "unknown".into(),
                    size: data.len() as u64,
                    sha256: hash,
                })),
            }))
            .await;

        // send data chunks
        for chunk in data.chunks(64 * 1024) {
            if tx
                .send(Ok(FileChunk {
                    payload: Some(file_chunk::Payload::Data(chunk.to_vec())),
                }))
                .await
                .is_err()
            {
                break;
            }
        }

        Ok(Response::new(ReceiverStream::new(rx)))
    }
}

fn internal<E: std::fmt::Display>(e: E) -> Status {
    Status::internal(e.to_string())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let addr = "[::1]:50051".parse()?;
    let file_service = Service::default();

    tokio::spawn(async move {
        Server::builder()
            .add_service(FileServiceServer::new(file_service))
            .serve(addr)
            .await
            .unwrap();
    });

    Ok(())
}
