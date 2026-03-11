pub mod api_error;
pub mod models;
pub mod routes;
pub mod server;
pub mod state;
#[cfg(test)]
pub mod tests;

pub use api_error::{ApiError, ApiResult};
pub use models::*;
pub use server::run_server;
pub use state::AppState;
