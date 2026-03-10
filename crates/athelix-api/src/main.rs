use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    
    // Initialize logging
    athelix_api::router::init_logging();
    
    // Create application state
    let state = std::sync::Arc::new(athelix_api::AppState::new());
    
    // Create router
    let app = athelix_api::router::create_router(state);
    
    // Handle for graceful shutdown
    let handle = axum_server::Handle::new();
    
    // Clone handle for the shutdown task
    let handle_clone = handle.clone();
    
    // Spawn graceful shutdown handler
    tokio::spawn(async move {
        use tokio::signal;
        
        // Wait for Ctrl+C
        signal::ctrl_c().await.expect("Failed to listen for ctrl+c");
        
        println!("\nShutting down gracefully...");
        handle_clone.graceful_shutdown(Some(std::time::Duration::from_secs(10)));
    });
    
    // Build and run server
    axum_server::bind(addr)
        .handle(handle)
        .serve(app.into_make_service())
        .await
        .expect("Server error");
}
