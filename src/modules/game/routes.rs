// src/modules/game/routes.rs
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use super::models::*;
use super::service::GameService;

pub async fn spin(
    State(game_service): State<GameService>,
    Extension(user_id): Extension<i64>,
    Json(payload): Json<SpinRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    match game_service.process_spin(user_id, payload).await {
        Ok(result) => Ok(Json(result)),
        Err(e) => {
            tracing::error!("Spin failed: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}