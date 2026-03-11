use crate::api_error::ApiError;
use crate::models::{Board, BoardResponse};
use athelix_core::engine::WorkflowStateMachine;
use athelix_core::models::{Task, TaskPriority, TaskStage};
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Clone)]
pub struct AppState {
    tasks: Arc<RwLock<Vec<Task>>>,
    board: Arc<RwLock<Option<Board>>>,
    workflow: Arc<WorkflowStateMachine>,
}

impl AppState {
    pub fn new() -> Self {
        let board = Board::new(
            "Athelix Flow".to_string(),
            "Plan-driven solo development board".to_string(),
        );

        Self {
            tasks: Arc::new(RwLock::new(seed_tasks(&board.id))),
            board: Arc::new(RwLock::new(Some(board))),
            workflow: Arc::new(WorkflowStateMachine::default()),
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

    pub async fn create_task(
        &self,
        title: String,
        description: Option<String>,
        board_id: String,
        priority: Option<TaskPriority>,
        status: Option<TaskStage>,
        tags: Vec<String>,
        assignee: Option<String>,
    ) -> Result<Task, ApiError> {
        self.ensure_board_exists(&board_id).await?;

        let mut task = Task::new(title, description.unwrap_or_default(), board_id);
        if let Some(priority) = priority {
            task.priority = priority;
        }
        if let Some(status) = status {
            task.status = status;
        }
        task.tags = tags;
        task.assignee = assignee;

        let mut tasks = self.tasks.write().await;
        tasks.push(task.clone());
        Ok(task)
    }

    pub async fn update_task(
        &self,
        id: &str,
        title: Option<String>,
        description: Option<String>,
        status: Option<TaskStage>,
        priority: Option<TaskPriority>,
        tags: Option<Vec<String>>,
        assignee: Option<String>,
    ) -> Result<Task, ApiError> {
        let mut tasks = self.tasks.write().await;
        let task = tasks
            .iter_mut()
            .find(|task| task.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("task with id '{id}' not found")))?;

        // Validate state transition through the workflow state machine
        if let Some(ref new_status) = status {
            self.workflow
                .assert_transition(task.status.clone(), new_status.clone())
                .map_err(|e| ApiError::Conflict(e.to_string()))?;
        }

        if let Some(title) = title {
            task.title = title;
        }
        if let Some(description) = description {
            task.description = description;
        }
        if let Some(status) = status {
            task.status = status;
        }
        if let Some(priority) = priority {
            task.priority = priority;
        }
        if let Some(tags) = tags {
            task.tags = tags;
        }
        if assignee.is_some() {
            task.assignee = assignee;
        }
        task.updated_at = chrono::Utc::now();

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
