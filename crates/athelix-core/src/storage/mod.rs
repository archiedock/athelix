use crate::{CoreError, Result};

pub struct Storage;

impl Storage {
    pub fn new() -> Self {
        Self
    }
    
    pub fn save(&self, key: &str, value: &[u8]) -> Result<()> {
        Ok(())
    }
    
    pub fn load(&self, key: &str) -> Result<Vec<u8>> {
        Ok(vec![])
    }
}

impl Default for Storage {
    fn default() -> Self {
        Self::new()
    }
}
