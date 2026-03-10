pub mod error;
pub mod handlers;
pub mod models;
pub mod router;
pub mod state;
#[cfg(test)]
pub mod tests;

pub use error::{ApiError, ApiResult};
pub use models::*;
pub use state::AppState;

use std::net::SocketAddr;
use std::sync::Arc;
use tracing::info;

/// Run the Axum server
pub async fn run_server(addr: SocketAddr) {
    // Initialize logging
    router::init_logging();

    // Create application state
    let state = Arc::new(AppState::new());

    // Create router
    let app = router::create_router(state);

    // Build and run server
    info!("Starting server on {}", addr);

    axum_server::bind(addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}
