use thiserror::Error;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("io error")]
    Io(#[from] std::io::Error),

    #[error("invalid json")]
    InvalidJson,
}