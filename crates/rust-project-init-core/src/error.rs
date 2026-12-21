//! Error types for rust-project-init-core

use std::path::PathBuf;
use thiserror::Error;

/// Result type alias using our Error type
pub type Result<T> = std::result::Result<T, Error>;

/// Errors that can occur during project generation
#[derive(Error, Debug)]
pub enum Error {
    #[error("Invalid project name: {0}. Project names must follow Rust package naming rules.")]
    InvalidProjectName(String),

    #[error("Template '{0}' not found. Available templates: {1}")]
    TemplateNotFound(String, String),

    #[error("Destination path already exists and is not empty: {0}")]
    DestinationNotEmpty(PathBuf),

    #[error("Failed to create directory: {0}")]
    DirectoryCreationFailed(#[source] std::io::Error),

    #[error("Failed to write file {path}: {source}")]
    FileWriteFailed {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("Failed to read template file {path}: {source}")]
    TemplateReadFailed {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("Template validation failed: {0}")]
    TemplateValidationFailed(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
