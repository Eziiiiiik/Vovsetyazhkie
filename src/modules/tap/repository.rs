// src/modules/tap/repository.rs
use sqlx::PgPool;
use super::models::TapLog;

pub struct TapRepository {
    pool: PgPool,
}

impl TapRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Сохранить лог тапов (для аналитики и античита)
    pub async fn log_taps(
        &self,
        user_id: i64,
        taps_count: i32,
        energy_gained: i64,
        session_duration_ms: i64,
        taps_per_second: f64,
    ) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO tap_logs (user_id, taps_count, energy_gained, session_duration_ms, taps_per_second)
            VALUES ($1, $2, $3, $4, $5)
            "#
        )
            .bind(user_id)
            .bind(taps_count)
            .bind(energy_gained)
            .bind(session_duration_ms)
            .bind(taps_per_second)
            .execute(&self.pool)
            .await?;

        Ok(())
    }

    /// Получить статистику тапов пользователя (для античита)
    pub async fn get_user_tap_stats(
        &self,
        user_id: i64,
        hours: i32,
    ) -> Result<Vec<TapLog>, sqlx::Error> {
        let logs = sqlx::query_as::<_, TapLog>(
            r#"
            SELECT * FROM tap_logs
            WHERE user_id = $1
              AND created_at > NOW() - INTERVAL '1 hour' * $2
            ORDER BY created_at DESC
            "#
        )
            .bind(user_id)
            .bind(hours)
            .fetch_all(&self.pool)
            .await?;

        Ok(logs)
    }
}