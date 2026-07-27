// src/modules/tap/routes.rs
use axum::{extract::{Extension, State}, http::StatusCode, response::IntoResponse, Json};
use crate::AppState;
use crate::modules::auth::TelegramUser;
use super::models::TapRequest;

pub async fn tap(
    State(state): State<AppState>,
    Extension(user): Extension<TelegramUser>,
    Json(payload): Json<TapRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    match state.tap_service.process_taps(user.id, payload).await {
        Ok(result) => Ok(Json(result)),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}