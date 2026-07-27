// src/modules/game/repository.rs
use sqlx::PgPool;
use super::models::{Spin, SpinType};

#[derive(Clone)]
pub struct GameRepository {
    pool: PgPool,
}

impl GameRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn save_spin(
        &self,
        user_id: i64,
        spin_type: &SpinType,
        bet_amount: i64,
        win_amount: i64,
        symbols: &[String],
        is_jackpot: bool,
    ) -> Result<i64, sqlx::Error> {
        let spin_type_str = match spin_type {
            SpinType::Normal => "normal",
            SpinType::Star => "star",
        };

        let symbols_json = serde_json::to_value(symbols).unwrap();

        let result = sqlx::query_scalar::<_, i64>(
            r#"
            INSERT INTO spins (user_id, spin_type, bet_amount, win_amount, symbols, is_jackpot)
            VALUES ($1, $2, $3, $4, $5, $6)
            RETURNING id
            "#
        )
            .bind(user_id)
            .bind(spin_type_str)
            .bind(bet_amount)
            .bind(win_amount)
            .bind(symbols_json)
            .bind(is_jackpot)
            .fetch_one(&self.pool)
            .await?;

        Ok(result)
    }

    pub async fn get_user_spins(
        &self,
        user_id: i64,
        limit: i64,
    ) -> Result<Vec<Spin>, sqlx::Error> {
        let spins = sqlx::query_as::<_, Spin>(
            r#"
            SELECT * FROM spins
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#
        )
            .bind(user_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;

        Ok(spins)
    }
}