use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TaskStage {
    Backlog,
    Planning,
    Design,
    Review,
    Implementation,
    Testing,
    Done,
}

impl TaskStage {
    pub fn all() -> [TaskStage; 7] {
        [
            TaskStage::Backlog,
            TaskStage::Planning,
            TaskStage::Design,
            TaskStage::Review,
            TaskStage::Implementation,
            TaskStage::Testing,
            TaskStage::Done,
        ]
    }

    pub fn label(&self) -> &'static str {
        match self {
            TaskStage::Backlog => "Backlog",
            TaskStage::Planning => "Planning",
            TaskStage::Design => "Design",
            TaskStage::Review => "Review",
            TaskStage::Implementation => "Implementation",
            TaskStage::Testing => "Testing",
            TaskStage::Done => "Done",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum TaskPriority {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub description: String,
    pub status: TaskStage,
    pub priority: TaskPriority,
    pub board_id: String,
    pub tags: Vec<String>,
    pub assignee: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Task {
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        board_id: impl Into<String>,
    ) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title: title.into(),
            description: description.into(),
            status: TaskStage::Backlog,
            priority: TaskPriority::Medium,
            board_id: board_id.into(),
            tags: Vec::new(),
            assignee: None,
            created_at: now,
            updated_at: now,
        }
    }
}
