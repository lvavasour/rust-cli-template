//! Error types for the core library.

use thiserror::Error;

/// Core library errors
#[derive(Error, Debug)]
pub enum CoreError {
    /// Invalid input provided
    #[error("Invalid input: {0}")]
    InvalidInput(String),

    /// IO error occurred
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Generic error
    #[error("Error: {0}")]
    Other(String),
}
