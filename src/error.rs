//! Error types for the joshua crate.

use thiserror::Error;

/// Errors that can occur in joshua operations.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum JoshuaError {
    /// Invalid parameter provided.
    #[error("invalid parameter: {0}")]
    InvalidParameter(String),

    /// Simulation engine error.
    #[error("simulation error: {0}")]
    SimulationError(String),

    /// NPC system error.
    #[error("NPC error: {0}")]
    NpcError(String),

    /// Script execution error.
    #[error("script error: {0}")]
    ScriptError(String),

    /// Replay system error.
    #[error("replay error: {0}")]
    ReplayError(String),

    /// I/O error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
}

/// Convenience result type for joshua operations.
pub type Result<T> = std::result::Result<T, JoshuaError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_display() {
        let e = JoshuaError::InvalidParameter("bad tick rate".into());
        assert!(e.to_string().contains("bad tick rate"));
    }

    #[test]
    fn error_from_io() {
        let io_err = std::io::Error::new(std::io::ErrorKind::NotFound, "missing");
        let e: JoshuaError = io_err.into();
        assert!(e.to_string().contains("missing"));
    }
}
