use athelix_core::AthelixCore;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SkillsError {
    #[error("Skill not found: {0}")]
    NotFound(String),
    #[error("Execution error: {0}")]
    Execution(String),
}

pub type Result<T> = std::result::Result<T, SkillsError>;

pub struct SkillsRegistry {
    _core: AthelixCore,
}

impl SkillsRegistry {
    pub fn new() -> Self {
        Self {
            _core: AthelixCore::new(),
        }
    }
    
    pub fn list_skills(&self) -> Vec<String> {
        vec![]
    }
    
    pub fn execute(&self, skill: &str) -> Result<()> {
        Err(SkillsError::NotFound(skill.to_string()))
    }
}

impl Default for SkillsRegistry {
    fn default() -> Self {
        Self::new()
    }
}
