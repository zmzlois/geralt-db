use thiserror::Error;

/// every way a core operation can fail.
#[derive(Debug, Error)]
pub enum GeraltError {
    #[error("vector has dimension {actual}, collection expects {expected}")]
    DimensionMismatch { expected: usize, actual: usize },

    #[error("collection `{0}` not found")]
    CollectionNotFound(String),

    #[error("collection `{0}` already exists")]
    CollectionExists(String),

    #[error("collection name must not be empty")]
    InvalidName,

    #[error("dimension must be greater than zero")]
    InvalidDimension,

    #[error("snapshot io failed: {0}")]
    Io(#[from] std::io::Error),

    #[error("snapshot encoding failed: {0}")]
    Encoding(#[from] postcard::Error),
}

pub type Result<T> = std::result::Result<T, GeraltError>;
