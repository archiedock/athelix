use crate::api_error::ApiResult;
use crate::models::BoardResponse;
use crate::state::AppState;
use axum::{extract::State, Json};
use std::sync::Arc;

pub async fn get_board(
    State(state): State<Arc<AppState>>,
) -> ApiResult<Json<BoardResponse>> {
    Ok(Json(state.get_board().await?))
}
