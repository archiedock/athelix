pub mod engine;
pub mod models;
pub mod storage;
pub mod sync;
pub mod task_state;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Engine error: {0}")]
    Engine(String),
    #[error("Storage error: {0}")]
    Storage(String),
    #[error("Sync error: {0}")]
    Sync(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;

pub struct AthelixCore {
    // Core components will be initialized here
}

impl AthelixCore {
    pub fn new() -> Self {
        Self {}
    }
}

impl Default for AthelixCore {
    fn default() -> Self {
        Self::new()
    }
}
