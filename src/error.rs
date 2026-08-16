use thiserror::Error;

#[derive(Debug, Error)]
pub enum ScrapeError {
    #[error("parse error: {0}")]
    Parse(String),
    #[error("network error: {0}")]
    Network(String),
    #[error("io error: {0}")]
    Io(String),
}
