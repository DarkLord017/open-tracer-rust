use thiserror::Error;


#[derive(Error, Debug)]
pub enum IngestError {
    #[error("RPC error: {0}")]
    RpcError(#[from] reqwest::Error),
    #[error("Storage error: {0}")]
    StorageError(#[from] storage::error::StorageError),
    #[error("Stream read error: {0}")]
    StreamReadError(#[from] std::io::Error),
}