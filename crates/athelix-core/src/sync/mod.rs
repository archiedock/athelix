use crate::{CoreError, Result};

pub struct Sync;

impl Sync {
    pub fn new() -> Self {
        Self
    }
    
    pub fn sync(&self) -> Result<()> {
        Ok(())
    }
}

impl Default for Sync {
    fn default() -> Self {
        Self::new()
    }
}
