use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesignDocument {
    pub id: String,
    pub task_id: String,
    pub title: String,
    pub summary: String,
    pub created_at: DateTime<Utc>,
}

impl DesignDocument {
    pub fn new(
        task_id: impl Into<String>,
        title: impl Into<String>,
        summary: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            task_id: task_id.into(),
            title: title.into(),
            summary: summary.into(),
            created_at: Utc::now(),
        }
    }
}
