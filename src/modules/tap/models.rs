// src/modules/tap/models.rs
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Запрос на тап (клиент отправляет batch)
#[derive(Debug, Deserialize)]
pub struct TapRequest {
    pub taps_count: i32,           // сколько тапов сделал
    pub session_start: i64,        // timestamp начала сессии (мс)
    pub session_end: i64,          // timestamp конца сессии (мс)
}

/// Ответ на тап
#[derive(Debug, Serialize)]
pub struct TapResponse {
    pub energy_gained: i64,
    pub new_energy: i64,
    pub max_energy: i64,
    pub xp_gained: i64,
    pub level_up: Option<crate::modules::user::models::LevelUpResult>,
    pub valid_taps: i32,           // сколько тапов засчитано (после фильтрации читеров)
}

/// Запись о тапе в БД (для аналитики)
#[derive(Debug, Clone, FromRow)]
pub struct TapLog {
    pub id: i64,
    pub user_id: i64,
    pub taps_count: i32,
    pub energy_gained: i64,
    pub session_duration_ms: i64,
    pub taps_per_second: f64,
    pub created_at: chrono::NaiveDateTime,
}

/// Ошибки тапалки
#[derive(Debug, thiserror::Error)]
pub enum TapError {
    #[error("Too many taps in request (max 100)")]
    TooManyTaps,

    #[error("Taps too fast (max 10 per second)")]
    TapsTooFast,

    #[error("Invalid session duration")]
    InvalidSession,
}