pub mod board;
pub mod tasks;
pub mod workers;

use crate::state::AppState;
use axum::{
    routing::{delete, get, patch, post},
    Json, Router,
};
use std::sync::Arc;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn create_router(state: Arc<AppState>) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .route("/api/health", get(health_check))
        .route("/api/board", get(board::get_board))
        .route("/api/tasks", get(tasks::get_tasks))
        .route("/api/tasks", post(tasks::create_task))
        .route("/api/tasks/:id", get(tasks::get_task))
        .route("/api/tasks/:id", patch(tasks::update_task))
        .route("/api/tasks/:id", delete(tasks::delete_task))
        .route("/api/workers", get(workers::get_workers))
        .route("/api/workers", post(workers::create_worker))
        .route("/api/workers/:id", get(workers::get_worker))
        .route("/api/workers/:id", patch(workers::update_worker))
        .route("/api/workers/:id", delete(workers::delete_worker))
        .route("/api/workers/:id/status", get(workers::get_worker_status))
        .with_state(state)
        .layer(TraceLayer::new_for_http())
        .layer(cors)
}

pub fn init_logging() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "athelix_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .try_init()
        .ok();
}

pub async fn health_check() -> Json<crate::models::HealthResponse> {
    Json(crate::models::HealthResponse {
        status: "ok".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}
