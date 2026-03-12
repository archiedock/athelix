use crate::api_error::ApiResult;
use crate::models::{RegisterWorkerRequest, WorkerHeartbeatRequest, WorkerResponse};
use crate::state::{AppState, RegisterWorkerInput, WorkerHeartbeatInput};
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

pub async fn register_worker(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterWorkerRequest>,
) -> ApiResult<Json<WorkerResponse>> {
    payload.validate()?;

    let worker = state
        .register_worker(RegisterWorkerInput { name: payload.name })
        .await?;

    Ok(Json(WorkerResponse::from(worker)))
}

pub async fn post_worker_heartbeat(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(payload): Json<WorkerHeartbeatRequest>,
) -> ApiResult<Json<WorkerResponse>> {
    payload.validate()?;

    let worker = state
        .record_worker_heartbeat(
            &id,
            WorkerHeartbeatInput {
                current_task_id: payload.current_task_id,
            },
        )
        .await?;

    Ok(Json(WorkerResponse::from(worker)))
}
