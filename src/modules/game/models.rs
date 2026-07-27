// src/modules/game/models.rs
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpinRequest {
    pub bet_amount: i64,
    pub spin_type: SpinType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum SpinType {
    Normal,
    Star,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpinResponse {
    pub symbols: Vec<String>,
    pub win_amount: i64,
    pub is_jackpot: bool,
    pub new_balance: i64,
    pub xp_gained: i64,
    pub level_up: Option<crate::modules::character::models::LevelUpDetails>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Spin {
    pub id: i64,
    pub user_id: i64,
    pub spin_type: String,
    pub bet_amount: i64,
    pub win_amount: i64,
    pub symbols: serde_json::Value,
    pub is_jackpot: bool,
    pub created_at: chrono::NaiveDateTime,
}