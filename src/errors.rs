//! Error types for the Claude Agent SDK.

use thiserror::Error;

/// Main error type for SDK operations.
#[derive(Error, Debug)]
pub enum SdkError {
    /// CLI binary not found
    #[error("Claude Code CLI not found: {message}")]
    CliNotFound { message: String },

    /// Failed to connect to CLI
    #[error("Connection failed: {message}")]
    Connection { message: String },

    /// Process exited with error
    #[error("Process error (exit code {exit_code}): {message}")]
    Process { message: String, exit_code: i32 },

    /// JSON parsing error
    #[error("JSON decode error: {message}")]
    JsonDecode { message: String, source: serde_json::Error },

    /// Control protocol error
    #[error("Control protocol error: {message}")]
    ControlProtocol { message: String },

    /// Timeout waiting for response
    #[error("Timeout: {message}")]
    Timeout { message: String },

    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// Transport not ready
    #[error("Transport not ready: {message}")]
    NotReady { message: String },

    /// Invalid configuration
    #[error("Invalid configuration: {message}")]
    InvalidConfig { message: String },

    /// Internal SDK error
    #[error("Internal error: {message}")]
    Internal { message: String },
}

impl SdkError {
    pub fn cli_not_found(message: impl Into<String>) -> Self {
        Self::CliNotFound {
            message: message.into(),
        }
    }

    pub fn connection(message: impl Into<String>) -> Self {
        Self::Connection {
            message: message.into(),
        }
    }

    pub fn process(message: impl Into<String>, exit_code: i32) -> Self {
        Self::Process {
            message: message.into(),
            exit_code,
        }
    }

    pub fn json_decode(message: impl Into<String>, source: serde_json::Error) -> Self {
        Self::JsonDecode {
            message: message.into(),
            source,
        }
    }

    pub fn control_protocol(message: impl Into<String>) -> Self {
        Self::ControlProtocol {
            message: message.into(),
        }
    }

    pub fn timeout(message: impl Into<String>) -> Self {
        Self::Timeout {
            message: message.into(),
        }
    }

    pub fn not_ready(message: impl Into<String>) -> Self {
        Self::NotReady {
            message: message.into(),
        }
    }

    pub fn invalid_config(message: impl Into<String>) -> Self {
        Self::InvalidConfig {
            message: message.into(),
        }
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::Internal {
            message: message.into(),
        }
    }
}

pub type Result<T> = std::result::Result<T, SdkError>;
