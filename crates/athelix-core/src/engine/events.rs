use crate::models::TaskStage;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum WorkflowEvent {
    TaskCreated { task_id: String },
    TaskMoved { task_id: String, from: TaskStage, to: TaskStage },
    ReviewRequested { task_id: String },
    Released { task_id: String },
}
