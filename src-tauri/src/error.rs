// error.rs – Unified error type for the 452.engine

use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("Parse error: {0}")]
    Parse(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Unknown table name: {0}")]
    UnknownTable(String),

    #[error("IO error: {0}")]
    Io(String),
}
