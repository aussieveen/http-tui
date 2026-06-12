use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Failed to load data: {0}")]
    Load(String),
    #[error("Failed to save data: {0}")]
    Save(String),
    #[error("HTTP error: {0}")]
    Http(String),
}
