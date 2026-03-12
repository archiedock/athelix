use crate::api_error::ApiError;
use crate::models::{Board, BoardResponse};
use athelix_core::engine::WorkflowStateMachine;
use athelix_core::models::{
    Task, TaskPriority, TaskStage, Worker, WorkerBackend, WorkerKind, WorkerStatus,
};
use chrono::{DateTime, Utc};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    tasks: Arc<RwLock<Vec<Task>>>,
    workers: Arc<RwLock<Vec<Worker>>>,
    board: Arc<RwLock<Option<Board>>>,
    workflow: Arc<WorkflowStateMachine>,
}

pub struct CreateTaskInput {
    pub title: String,
    pub description: Option<String>,
    pub board_id: String,
    pub priority: Option<TaskPriority>,
    pub status: Option<TaskStage>,
    pub tags: Vec<String>,
    pub assignee: Option<String>,
}

pub struct UpdateTaskInput {
    pub title: Option<String>,
    pub description: Option<String>,
    pub status: Option<TaskStage>,
    pub priority: Option<TaskPriority>,
    pub tags: Option<Vec<String>>,
    pub assignee: Option<Option<String>>,
}

pub struct CreateWorkerInput {
    pub name: String,
    pub kind: WorkerKind,
    pub backend: WorkerBackend,
    pub status: Option<WorkerStatus>,
}

pub struct UpdateWorkerInput {
    pub name: Option<String>,
    pub kind: Option<WorkerKind>,
    pub backend: Option<WorkerBackend>,
    pub status: Option<WorkerStatus>,
    pub last_heartbeat_at: Option<DateTime<Utc>>,
}

impl AppState {
    pub fn new() -> Self {
        let board = Board::new(
            "Athelix Flow".to_string(),
            "Plan-driven solo development board".to_string(),
        );

        Self {
            tasks: Arc::new(RwLock::new(seed_tasks(&board.id))),
            workers: Arc::new(RwLock::new(seed_workers())),
            board: Arc::new(RwLock::new(Some(board))),
            workflow: Arc::new(WorkflowStateMachine),
        }
    }

    pub async fn get_all_tasks(&self) -> Vec<Task> {
        self.tasks.read().await.clone()
    }

    pub async fn get_task(&self, id: &str) -> Result<Task, ApiError> {
        self.tasks
            .read()
            .await
            .iter()
            .find(|task| task.id == id)
            .cloned()
            .ok_or_else(|| ApiError::NotFound(format!("task with id '{id}' not found")))
    }

    pub async fn create_task(&self, input: CreateTaskInput) -> Result<Task, ApiError> {
        let title = input.title.trim().to_string();
        let board_id = input.board_id.trim().to_string();
        let assignee = input.assignee.map(|assignee| assignee.trim().to_string());

        self.ensure_board_exists(&board_id).await?;

        let mut task = Task::new(title, input.description.unwrap_or_default(), board_id);
        if let Some(priority) = input.priority {
            task.priority = priority;
        }
        if let Some(status) = input.status {
            task.status = status;
        }
        task.tags = input.tags;
        task.assignee = assignee;

        let mut tasks = self.tasks.write().await;
        tasks.push(task.clone());
        Ok(task)
    }

    pub async fn update_task(&self, id: &str, input: UpdateTaskInput) -> Result<Task, ApiError> {
        let mut tasks = self.tasks.write().await;
        let task = tasks
            .iter_mut()
            .find(|task| task.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("task with id '{id}' not found")))?;

        if let Some(ref new_status) = input.status {
            self.workflow
                .assert_transition(task.status.clone(), new_status.clone())
                .map_err(|e| ApiError::Conflict(e.to_string()))?;
        }

        if let Some(title) = input.title {
            task.title = title.trim().to_string();
        }
        if let Some(description) = input.description {
            task.description = description;
        }
        if let Some(status) = input.status {
            task.status = status;
        }
        if let Some(priority) = input.priority {
            task.priority = priority;
        }
        if let Some(tags) = input.tags {
            task.tags = tags;
        }
        if let Some(assignee) = input.assignee {
            task.assignee = assignee.map(|assignee| assignee.trim().to_string());
        }
        task.updated_at = Utc::now();

        Ok(task.clone())
    }

    pub async fn delete_task(&self, id: &str) -> Result<(), ApiError> {
        let mut tasks = self.tasks.write().await;
        let before = tasks.len();
        tasks.retain(|task| task.id != id);
        if before == tasks.len() {
            return Err(ApiError::NotFound(format!("task with id '{id}' not found")));
        }
        Ok(())
    }

    pub async fn get_all_workers(&self) -> Vec<Worker> {
        self.workers.read().await.clone()
    }

    pub async fn get_worker(&self, id: &str) -> Result<Worker, ApiError> {
        self.workers
            .read()
            .await
            .iter()
            .find(|worker| worker.id == id)
            .cloned()
            .ok_or_else(|| ApiError::NotFound(format!("worker with id '{id}' not found")))
    }

    pub async fn create_worker(&self, input: CreateWorkerInput) -> Result<Worker, ApiError> {
        let name = input.name.trim().to_string();
        let mut workers = self.workers.write().await;
        if workers.iter().any(|worker| worker.name == name) {
            return Err(ApiError::Conflict(format!(
                "worker with name '{name}' already exists"
            )));
        }

        let mut worker = Worker::new(name, input.kind, input.backend);
        if let Some(status) = input.status {
            worker.status = status;
        }
        workers.push(worker.clone());
        Ok(worker)
    }

    pub async fn update_worker(
        &self,
        id: &str,
        input: UpdateWorkerInput,
    ) -> Result<Worker, ApiError> {
        let mut workers = self.workers.write().await;

        if let Some(ref name) = input.name {
            let trimmed = name.trim();
            if workers
                .iter()
                .any(|worker| worker.id != id && worker.name == trimmed)
            {
                return Err(ApiError::Conflict(format!(
                    "worker with name '{trimmed}' already exists"
                )));
            }
        }

        let worker = workers
            .iter_mut()
            .find(|worker| worker.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("worker with id '{id}' not found")))?;

        if let Some(name) = input.name {
            worker.name = name.trim().to_string();
        }
        if let Some(kind) = input.kind {
            worker.kind = kind;
        }
        if let Some(backend) = input.backend {
            worker.backend = backend;
        }
        if let Some(status) = input.status {
            worker.status = status;
        }
        if let Some(last_heartbeat_at) = input.last_heartbeat_at {
            worker.last_heartbeat_at = Some(last_heartbeat_at);
        }
        worker.updated_at = Utc::now();

        Ok(worker.clone())
    }

    pub async fn delete_worker(&self, id: &str) -> Result<(), ApiError> {
        let mut workers = self.workers.write().await;
        let before = workers.len();
        workers.retain(|worker| worker.id != id);
        if before == workers.len() {
            return Err(ApiError::NotFound(format!(
                "worker with id '{id}' not found"
            )));
        }
        Ok(())
    }

    pub async fn get_board(&self) -> Result<BoardResponse, ApiError> {
        let board = self
            .board
            .read()
            .await
            .clone()
            .ok_or_else(|| ApiError::NotFound("board not found".to_string()))?;
        let tasks = self.tasks.read().await.clone();
        Ok(BoardResponse::new(board, &tasks))
    }

    async fn ensure_board_exists(&self, board_id: &str) -> Result<(), ApiError> {
        let board = self.board.read().await;
        match board.as_ref() {
            Some(board) if board.id == board_id => Ok(()),
            Some(_) => Err(ApiError::BoardNotFound(board_id.to_string())),
            None => Err(ApiError::BoardNotFound(board_id.to_string())),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

fn seed_tasks(board_id: &str) -> Vec<Task> {
    let seeds = [
        (
            "梳理 Athelix MVP 工作流",
            "根据 plan.md 确定 Phase 1 可交付范围与状态列定义。",
            TaskStage::Planning,
            TaskPriority::High,
            vec!["mvp".to_string(), "workflow".to_string()],
        ),
        (
            "补齐设计文档模板",
            "准备 feature-design 与 api-spec 的基础模板。",
            TaskStage::Design,
            TaskPriority::Medium,
            vec!["docs".to_string()],
        ),
        (
            "拆分 API 路由",
            "将 tasks 与 board 端点拆到独立模块，便于后续扩展。",
            TaskStage::Implementation,
            TaskPriority::High,
            vec!["rust".to_string(), "api".to_string()],
        ),
        (
            "验证看板 UI",
            "确保前端可以消费 /api/board 并完成基础交互。",
            TaskStage::Testing,
            TaskPriority::Medium,
            vec!["vue".to_string(), "board".to_string()],
        ),
    ];

    seeds
        .into_iter()
        .map(|(title, description, status, priority, tags)| {
            let mut task = Task::new(title, description, board_id.to_string());
            task.status = status;
            task.priority = priority;
            task.tags = tags;
            task
        })
        .collect()
}

fn seed_workers() -> Vec<Worker> {
    let seeds = [
        (
            "codex-planner",
            WorkerKind::Codex,
            WorkerBackend::Api,
            WorkerStatus::Idle,
        ),
        (
            "local-runner",
            WorkerKind::Local,
            WorkerBackend::Local,
            WorkerStatus::Busy,
        ),
    ];

    seeds
        .into_iter()
        .map(|(name, kind, backend, status)| {
            let mut worker = Worker::new(name, kind, backend);
            worker.status = status;
            worker
        })
        .collect()
}
