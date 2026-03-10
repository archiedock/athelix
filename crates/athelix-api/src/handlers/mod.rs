use crate::{
    error::ApiResult,
    models::{
        BoardStatusResponse, CreateTaskRequest, HealthResponse, TaskResponse,
        UpdateTaskRequest,
    },
    state::AppState,
};
use axum::{
    extract::{Path, State},
    Json,
};
use std::sync::Arc;
use validator::Validate;

/// Health check endpoint
pub async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

/// Get all tasks
pub async fn get_tasks(State(state): State<Arc<AppState>>) -> ApiResult<Json<Vec<TaskResponse>>> {
    let tasks = state.get_all_tasks().await;
    let responses: Vec<TaskResponse> = tasks.into_iter().map(TaskResponse::from).collect();
    Ok(Json(responses))
}

/// Get a specific task by ID
pub async fn get_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> ApiResult<Json<TaskResponse>> {
    let task = state.get_task(&id).await?;
    Ok(Json(TaskResponse::from(task)))
}

/// Create a new task
pub async fn create_task(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateTaskRequest>,
) -> ApiResult<Json<TaskResponse>> {
    // Validate the request
    payload.validate()?;

    let task = state
        .create_task(
            payload.title,
            payload.description,
            payload.board_id,
            payload.priority,
        )
        .await;

    Ok(Json(TaskResponse::from(task)))
}

/// Update an existing task
pub async fn update_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTaskRequest>,
) -> ApiResult<Json<TaskResponse>> {
    // Validate the request
    payload.validate()?;

    let task = state
        .update_task(
            &id,
            payload.title,
            payload.description,
            payload.status,
            payload.priority,
        )
        .await?;

    Ok(Json(TaskResponse::from(task)))
}

/// Delete a task
pub async fn delete_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    state.delete_task(&id).await?;
    Ok(Json(serde_json::json!({
        "message": "Task deleted successfully"
    })))
}

/// Get board status
pub async fn get_board_status(
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<BoardStatusResponse>> {
    let status = state.get_board_status().await?;
    Ok(Json(status))
}
