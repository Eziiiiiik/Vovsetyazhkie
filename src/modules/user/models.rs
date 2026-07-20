// src/modules/user/models.rs
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Пользователь в базе данных
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct User {
    pub id: i64,
    pub telegram_id: i64,
    pub username: Option<String>,
    pub first_name: Option<String>,

    // Балансы
    pub balance_coins: i64,
    pub balance_energy: i64,
    pub max_energy: i64,
    pub energy_per_tap: i32,
    pub energy_regen_rate: i32, // единиц в минуту

    // Прокачка персонажа
    pub character_level: i32,
    pub character_xp: i64,
    pub character_luck_bonus: f64,      // 0.15 = +15%
    pub character_multiplier: f64,      // 1.3 = x1.3

    // Метаданные
    pub last_energy_regen: chrono::NaiveDateTime, // Когда последний раз регенерировали энергию
    pub created_at: chrono::NaiveDateTime,
    pub last_active: chrono::NaiveDateTime,
}

/// Публичный профиль (то, что видит клиент)
#[derive(Debug, Serialize)]
pub struct UserProfile {
    pub telegram_id: i64,
    pub username: Option<String>,
    pub first_name: Option<String>,
    pub balance_coins: i64,
    pub balance_energy: i64,
    pub max_energy: i64,
    pub energy_per_tap: i32,
    pub character_level: i32,
    pub character_xp: i64,
    pub xp_to_next_level: i64,
    pub character_luck_bonus: f64,
    pub character_multiplier: f64,
}

/// Данные для создания пользователя (из Telegram initData)
#[derive(Debug, Deserialize)]
pub struct TelegramUser {
    pub id: i64,
    pub username: Option<String>,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
}

/// Результат прокачки (для UI)
#[derive(Debug, Serialize)]
pub struct LevelUpResult {
    pub new_level: i32,
    pub new_luck_bonus: f64,
    pub new_multiplier: f64,
    pub unlocked_skills: Vec<String>,
}