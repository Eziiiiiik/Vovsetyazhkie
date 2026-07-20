// src/modules/tap/routes.rs
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use super::models::*;
use super::service::TapService;
use crate::modules::user::models::TelegramUser;

/// POST /api/tap
/// Обработать batch тапов
pub async fn tap(
    State(tap_service): State<TapService>,
    Extension(telegram_user): Extension<TelegramUser>,
    Json(payload): Json<TapRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    match tap_service.process_taps(telegram_user.id, payload).await {
        Ok(result) => Ok(Json(result)),
        Err(e) => {
            tracing::error!("Tap failed: {}", e);
            match e {
                TapError::TooManyTaps => Err(StatusCode::BAD_REQUEST),
                TapError::TapsTooFast => Err(StatusCode::TOO_MANY_REQUESTS),
                TapError::InvalidSession => Err(StatusCode::BAD_REQUEST),
            }
        }
    }
}