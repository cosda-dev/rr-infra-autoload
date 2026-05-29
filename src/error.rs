use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AutoloadError {
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),

    #[error("yaml error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("scan root not found: {0}")]
    MissingRoot(PathBuf),

    #[error("invalid file name for path: {0}")]
    InvalidFileName(PathBuf),
}

pub type Result<T> = std::result::Result<T, AutoloadError>;
