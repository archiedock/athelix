use crate::models::{Board, BoardTaskCounts, BoardStatusResponse, Task, TaskPriority, TaskStatus};
use crate::error::ApiError;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    /// In-memory task storage (in production, use a database)
    tasks: Arc<RwLock<Vec<Task>>>,
    /// In-memory board storage
    board: Arc<RwLock<Option<Board>>>,
}

impl AppState {
    pub fn new() -> Self {
        // Initialize with a default board
        let board = Board::new("Main Board".to_string(), "Default task board".to_string());
        
        Self {
            tasks: Arc::new(RwLock::new(Vec::new())),
            board: Arc::new(RwLock::new(Some(board))),
        }
    }

    // ==================== Task Operations ====================

    /// Get all tasks
    pub async fn get_all_tasks(&self) -> Vec<Task> {
        let tasks = self.tasks.read().await;
        tasks.clone()
    }

    /// Get task by ID
    pub async fn get_task(&self, id: &str) -> Result<Task, ApiError> {
        let tasks = self.tasks.read().await;
        tasks
            .iter()
            .find(|t| t.id == id)
            .cloned()
            .ok_or_else(|| ApiError::NotFound(format!("Task with id '{}' not found", id)))
    }

    /// Create a new task
    pub async fn create_task(
        &self,
        title: String,
        description: Option<String>,
        board_id: String,
        priority: Option<TaskPriority>,
    ) -> Task {
        let description = description.unwrap_or_default();
        let priority = priority.unwrap_or(TaskPriority::Medium);
        
        let mut task = Task::new(title, description, board_id);
        task.priority = priority;
        
        let mut tasks = self.tasks.write().await;
        tasks.push(task.clone());
        
        task
    }

    /// Update an existing task
    pub async fn update_task(
        &self,
        id: &str,
        title: Option<String>,
        description: Option<String>,
        status: Option<TaskStatus>,
        priority: Option<TaskPriority>,
    ) -> Result<Task, ApiError> {
        let mut tasks = self.tasks.write().await;
        
        let task = tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or_else(|| ApiError::NotFound(format!("Task with id '{}' not found", id)))?;
        
        if let Some(t) = title {
            task.title = t;
        }
        if let Some(d) = description {
            task.description = d;
        }
        if let Some(s) = status {
            task.status = s;
        }
        if let Some(p) = priority {
            task.priority = p;
        }
        task.updated_at = chrono::Utc::now();
        
        Ok(task.clone())
    }

    /// Delete a task
    pub async fn delete_task(&self, id: &str) -> Result<(), ApiError> {
        let mut tasks = self.tasks.write().await;
        
        let initial_len = tasks.len();
        tasks.retain(|t| t.id != id);
        
        if tasks.len() == initial_len {
            return Err(ApiError::NotFound(format!("Task with id '{}' not found", id)));
        }
        
        Ok(())
    }

    // ==================== Board Operations ====================

    /// Get board status
    pub async fn get_board_status(&self) -> Result<BoardStatusResponse, ApiError> {
        let board_guard = self.board.read().await;
        let board = board_guard
            .clone()
            .ok_or_else(|| ApiError::NotFound("Board not found".to_string()))?;
        
        let tasks_guard = self.tasks.read().await;
        let tasks: Vec<Task> = tasks_guard.clone();
        
        let todo = tasks.iter().filter(|t| t.status == TaskStatus::Todo).count();
        let in_progress = tasks.iter().filter(|t| t.status == TaskStatus::InProgress).count();
        let done = tasks.iter().filter(|t| t.status == TaskStatus::Done).count();
        
        Ok(BoardStatusResponse {
            board,
            tasks: BoardTaskCounts {
                todo,
                in_progress,
                done,
            },
            total_tasks: tasks.len(),
        })
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}
