use athelix_core::{AthelixCore, CoreError};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ApiError {
    #[error("Request error: {0}")]
    Request(String),
    #[error("Response error: {0}")]
    Response(String),
}

pub type Result<T> = std::result::Result<T, ApiError>;

pub struct AthelixApi {
    core: AthelixCore,
}

impl AthelixApi {
    pub fn new() -> Self {
        Self {
            core: AthelixCore::new(),
        }
    }
    
    pub fn process(&self, input: &str) -> Result<String> {
        Ok(format!("API: {}", input))
    }
}

impl Default for AthelixApi {
    fn default() -> Self {
        Self::new()
    }
}
