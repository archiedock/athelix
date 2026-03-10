use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ReviewDecision {
    Pending,
    Approved,
    ChangesRequested,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewRecord {
    pub id: String,
    pub task_id: String,
    pub reviewer: String,
    pub decision: ReviewDecision,
    pub notes: String,
    pub created_at: DateTime<Utc>,
}

impl ReviewRecord {
    pub fn new(
        task_id: impl Into<String>,
        reviewer: impl Into<String>,
        decision: ReviewDecision,
        notes: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            task_id: task_id.into(),
            reviewer: reviewer.into(),
            decision,
            notes: notes.into(),
            created_at: Utc::now(),
        }
    }
}
