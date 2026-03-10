use crate::routes;
use crate::AppState;
use std::net::SocketAddr;
use std::sync::Arc;
use tracing::info;

pub async fn run_server(addr: SocketAddr) {
    routes::init_logging();

    let state = Arc::new(AppState::new());
    let app = routes::create_router(state);
    let handle = axum_server::Handle::new();
    let shutdown_handle = handle.clone();

    tokio::spawn(async move {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to listen for ctrl+c");
        shutdown_handle.graceful_shutdown(Some(std::time::Duration::from_secs(10)));
    });

    info!("starting athelix api on {}", addr);

    axum_server::bind(addr)
        .handle(handle)
        .serve(app.into_make_service())
        .await
        .expect("server error");
}
