// src/modules/character/routes.rs
use axum::{extract::{Extension, State}, http::StatusCode, response::IntoResponse, Json};
use crate::AppState;
use crate::modules::auth::TelegramUser;
use super::models::{BoostXpRequest, BoostType};

pub async fn get_profile(
    State(state): State<AppState>,
    Extension(user): Extension<TelegramUser>,
) -> Result<impl IntoResponse, StatusCode> {
    match state.character_service.get_profile(user.id).await {
        Ok(profile) => Ok(Json(profile)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

pub async fn boost_xp(
    State(state): State<AppState>,
    Extension(user): Extension<TelegramUser>,
    Json(payload): Json<BoostXpRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    match state.character_service.boost_xp(user.id, payload.boost_type).await {
        Ok(result) => Ok(Json(result)),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

pub async fn claim_daily(
    State(state): State<AppState>,
    Extension(user): Extension<TelegramUser>,
) -> Result<impl IntoResponse, StatusCode> {
    match state.character_service.claim_daily_bonus(user.id).await {
        Ok(result) => Ok(Json(result)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}