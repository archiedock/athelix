use crate::api_error::ApiResult;
use crate::models::{
    CreateWorkerRequest, UpdateWorkerRequest, WorkerResponse, WorkerStatusResponse,
};
use crate::state::{AppState, CreateWorkerInput, UpdateWorkerInput};
use axum::{
    extract::{Path, State},
    Json,
};
use std::sync::Arc;
use validator::Validate;

pub async fn get_workers(
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<Vec<WorkerResponse>>> {
    let workers = state.get_all_workers().await;
    Ok(Json(
        workers.into_iter().map(WorkerResponse::from).collect(),
    ))
}

pub async fn get_worker(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> ApiResult<Json<WorkerResponse>> {
    let worker = state.get_worker(&id).await?;
    Ok(Json(WorkerResponse::from(worker)))
}

pub async fn get_worker_status(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> ApiResult<Json<WorkerStatusResponse>> {
    let worker = state.get_worker(&id).await?;
    Ok(Json(WorkerStatusResponse::from(worker)))
}

pub async fn create_worker(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateWorkerRequest>,
) -> ApiResult<Json<WorkerResponse>> {
    payload.validate()?;

    let worker = state
        .create_worker(CreateWorkerInput {
            name: payload.name,
            kind: payload.kind,
            backend: payload.backend,
            status: payload.status,
        })
        .await?;

    Ok(Json(WorkerResponse::from(worker)))
}

pub async fn update_worker(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<UpdateWorkerRequest>,
) -> ApiResult<Json<WorkerResponse>> {
    payload.validate()?;

    let worker = state
        .update_worker(
            &id,
            UpdateWorkerInput {
                name: payload.name,
                kind: None,
                backend: None,
                status: payload.status,
                last_heartbeat_at: payload.last_heartbeat_at,
            },
        )
        .await?;

    Ok(Json(WorkerResponse::from(worker)))
}

pub async fn delete_worker(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> ApiResult<Json<serde_json::Value>> {
    state.delete_worker(&id).await?;
    Ok(Json(
        serde_json::json!({ "message": "Worker deleted successfully" }),
    ))
}
