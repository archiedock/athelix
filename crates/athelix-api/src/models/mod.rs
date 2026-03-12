use athelix_core::engine::workflow::default_workflow;
use athelix_core::models::{Task, Worker};
pub use athelix_core::models::{TaskPriority, TaskStage, WorkerBackend, WorkerKind, WorkerStatus};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use validator::{Validate, ValidationError};

fn validate_non_blank_string(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        return Err(ValidationError::new("blank"));
    }

    Ok(())
}

fn validate_non_blank_owned_string(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        return Err(ValidationError::new("blank"));
    }

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Board {
    pub id: String,
    pub name: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

impl Board {
    pub fn new(name: String, description: String) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            name,
            description,
            created_at: Utc::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BoardColumn {
    pub id: TaskStage,
    pub name: String,
    pub description: String,
    pub task_count: usize,
}

#[derive(Debug, Serialize)]
pub struct BoardResponse {
    pub board: Board,
    pub columns: Vec<BoardColumn>,
    pub tasks: Vec<TaskResponse>,
    pub total_tasks: usize,
}

impl BoardResponse {
    pub fn new(board: Board, tasks: &[Task]) -> Self {
        let columns = default_workflow()
            .into_iter()
            .map(|column| BoardColumn {
                task_count: tasks.iter().filter(|task| task.status == column.id).count(),
                id: column.id,
                name: column.title.to_string(),
                description: column.description.to_string(),
            })
            .collect::<Vec<_>>();

        Self {
            board,
            columns,
            tasks: tasks.iter().cloned().map(TaskResponse::from).collect(),
            total_tasks: tasks.len(),
        }
    }
}

#[derive(Debug, Deserialize, Validate)]
pub struct CreateTaskRequest {
    #[validate(
        length(min = 1, max = 200),
        custom(function = "validate_non_blank_string")
    )]
    pub title: String,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
    pub priority: Option<TaskPriority>,
    pub status: Option<TaskStage>,
    #[validate(length(min = 1), custom(function = "validate_non_blank_string"))]
    pub board_id: String,
    pub tags: Option<Vec<String>>,
    #[validate(custom(function = "validate_non_blank_owned_string"))]
    pub assignee: Option<String>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct UpdateTaskRequest {
    #[validate(
        length(min = 1, max = 200),
        custom(function = "validate_non_blank_owned_string")
    )]
    pub title: Option<String>,
    #[validate(length(max = 2000))]
    pub description: Option<String>,
    pub status: Option<TaskStage>,
    pub priority: Option<TaskPriority>,
    pub tags: Option<Vec<String>>,
    #[validate(custom(function = "validate_non_blank_owned_string"))]
    pub assignee: Option<Option<String>>,
}

#[derive(Debug, Serialize)]
pub struct TaskResponse {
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

impl From<Task> for TaskResponse {
    fn from(task: Task) -> Self {
        Self {
            id: task.id,
            title: task.title,
            description: task.description,
            status: task.status,
            priority: task.priority,
            board_id: task.board_id,
            tags: task.tags,
            assignee: task.assignee,
            created_at: task.created_at,
            updated_at: task.updated_at,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct CreateWorkerRequest {
    #[validate(
        length(min = 1, max = 200),
        custom(function = "validate_non_blank_string")
    )]
    pub name: String,
    pub kind: WorkerKind,
    pub backend: WorkerBackend,
    pub status: Option<WorkerStatus>,
}

#[derive(Debug, Serialize, Deserialize, Validate)]
pub struct UpdateWorkerRequest {
    #[validate(
        length(min = 1, max = 200),
        custom(function = "validate_non_blank_owned_string")
    )]
    pub name: Option<String>,
    pub status: Option<WorkerStatus>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct WorkerResponse {
    pub id: String,
    pub name: String,
    pub kind: WorkerKind,
    pub backend: WorkerBackend,
    pub status: WorkerStatus,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
}

impl From<Worker> for WorkerResponse {
    fn from(worker: Worker) -> Self {
        Self {
            id: worker.id,
            name: worker.name,
            kind: worker.kind,
            backend: worker.backend,
            status: worker.status,
            created_at: worker.created_at,
            updated_at: worker.updated_at,
            last_heartbeat_at: worker.last_heartbeat_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct WorkerStatusResponse {
    pub id: String,
    pub status: WorkerStatus,
    pub updated_at: DateTime<Utc>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
}

impl From<Worker> for WorkerStatusResponse {
    fn from(worker: Worker) -> Self {
        Self {
            id: worker.id,
            status: worker.status,
            updated_at: worker.updated_at,
            last_heartbeat_at: worker.last_heartbeat_at,
        }
    }
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}
