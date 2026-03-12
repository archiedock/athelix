use crate::api_error::ApiResult;
use crate::models::{CreateTaskRequest, TaskResponse, UpdateTaskRequest};
use crate::state::{AppState, CreateTaskInput, UpdateTaskInput};
use axum::{
    extract::{Path, State},
    Json,
};
use std::sync::Arc;
use validator::Validate;

pub async fn get_tasks(State(state): State<Arc<AppState>>) -> ApiResult<Json<Vec<TaskResponse>>> {
    let tasks = state.get_all_tasks().await;
    Ok(Json(tasks.into_iter().map(TaskResponse::from).collect()))
}

pub async fn get_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> ApiResult<Json<TaskResponse>> {
    let task = state.get_task(&id).await?;
    Ok(Json(TaskResponse::from(task)))
}

pub async fn create_task(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateTaskRequest>,
) -> ApiResult<Json<TaskResponse>> {
    payload.validate()?;

    let task = state
        .create_task(CreateTaskInput {
            title: payload.title,
            description: payload.description,
            board_id: payload.board_id,
            priority: payload.priority,
            status: payload.status,
            tags: payload.tags.unwrap_or_default(),
            assignee: payload.assignee,
        })
        .await?;

    Ok(Json(TaskResponse::from(task)))
}

pub async fn update_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateTaskRequest>,
) -> ApiResult<Json<TaskResponse>> {
    payload.validate()?;

    let task = state
        .update_task(
            &id,
            UpdateTaskInput {
                title: payload.title,
                description: payload.description,
                status: payload.status,
                priority: payload.priority,
                tags: payload.tags,
                assignee: payload.assignee,
            },
        )
        .await?;

    Ok(Json(TaskResponse::from(task)))
}

pub async fn delete_task(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    state.delete_task(&id).await?;
    Ok(Json(
        serde_json::json!({ "message": "Task deleted successfully" }),
    ))
}
