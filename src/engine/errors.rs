use thiserror::Error;

#[derive(Debug, Error)]
pub enum VektaError {
    #[error("document with id {0} not found")]
    DocumentNotFound(u64),

    #[error("node with id {0} not found in graph")]
    #[allow(dead_code)]
    NodeNotFound(u64),

    #[error("dimension mismatch: expected {expected}, got {got}")]
    DimensionMismatch { expected: usize, got: usize },

    #[error("io error: {0}")]
    IoError(String),
}