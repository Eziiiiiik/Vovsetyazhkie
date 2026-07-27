// src/modules/game/routes.rs
use axum::{extract::{Extension, State}, http::StatusCode, response::IntoResponse, Json};
use crate::AppState;
use crate::modules::auth::TelegramUser;
use super::models::SpinRequest;

pub async fn spin(
    State(state): State<AppState>,
    Extension(user): Extension<TelegramUser>,
    Json(payload): Json<SpinRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    match state.game_service.process_spin(user.id, payload).await {
        Ok(result) => Ok(Json(result)),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}