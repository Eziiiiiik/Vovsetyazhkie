// src/modules/character/routes.rs
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use super::models::*;
use super::service::CharacterService;
use crate::modules::user::models::TelegramUser;

/// GET /api/character/profile
/// Получить профиль персонажа
pub async fn get_profile(
    State(character_service): State<CharacterService>,
    Extension(telegram_user): Extension<TelegramUser>,
) -> Result<impl IntoResponse, StatusCode> {
    // Сначала находим user_id по telegram_id
    // (в реальности это должно быть в middleware)
    let profile = character_service
        .get_profile(telegram_user.id)
        .await
        .map_err(|e| {
            tracing::error!("Get character profile failed: {}", e);
            StatusCode::INTERNAL_SERVER_ERROR
        })?;

    Ok(Json(profile))
}

/// POST /api/character/boost
/// Ускоренная прокачка за монеты
pub async fn boost_xp(
    State(character_service): State<CharacterService>,
    Extension(telegram_user): Extension<TelegramUser>,
    Json(payload): Json<BoostXpRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    match character_service.boost_xp(telegram_user.id, payload.boost_type).await {
        Ok(result) => Ok(Json(result)),
        Err(e) => {
            tracing::error!("Boost XP failed: {}", e);
            if e.to_string().contains("Insufficient") {
                Err(StatusCode::BAD_REQUEST)
            } else {
                Err(StatusCode::INTERNAL_SERVER_ERROR)
            }
        }
    }
}

/// POST /api/character/daily
/// Забрать ежедневный бонус
pub async fn claim_daily(
    State(character_service): State<CharacterService>,
    Extension(telegram_user): Extension<TelegramUser>,
) -> Result<impl IntoResponse, StatusCode> {
    match character_service.claim_daily_bonus(telegram_user.id).await {
        Ok(result) => Ok(Json(result)),
        Err(e) => {
            tracing::error!("Daily bonus failed: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}