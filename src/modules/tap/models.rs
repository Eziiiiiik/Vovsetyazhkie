// src/modules/tap/models.rs
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Deserialize)]
pub struct TapRequest {
    pub taps_count: i32,
    pub session_start: i64,
    pub session_end: i64,
}

#[derive(Debug, Serialize)]
pub struct TapResponse {
    pub energy_gained: i64,
    pub new_energy: i64,
    pub max_energy: i64,
    pub xp_gained: i64,
    pub level_up: Option<crate::modules::character::models::LevelUpDetails>,
    pub valid_taps: i32,
}

// 👇 ДОБАВЛЕНА ЭТА СТРУКТУРА ДЛЯ ЛОГИРОВАНИЯ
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

#[derive(Debug, thiserror::Error)]
pub enum TapError {
    #[error("Too many taps in request (max 100)")]
    TooManyTaps,

    #[error("Taps too fast (max 10 per second)")]
    TapsTooFast,

    #[error("Invalid session duration")]
    InvalidSession,
}