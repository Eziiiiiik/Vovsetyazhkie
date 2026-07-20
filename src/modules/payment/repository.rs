// src/modules/payment/repository.rs
use sqlx::PgPool;
use super::models::*;

pub struct PaymentRepository {
    pool: PgPool,
}

impl PaymentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Создать новый платеж
    pub async fn create_payment(
        &self,
        payment_id: &str,
        user_id: i64,
        telegram_id: i64,
        payment_type: &PaymentType,
        amount_stars: i32,
        amount_coins: i64,
    ) -> Result<Payment, sqlx::Error> {
        let payment_type_str = serde_json::to_string(payment_type).unwrap();

        let payment = sqlx::query_as::<_, Payment>(
            r#"
            INSERT INTO payments (
                payment_id, user_id, telegram_id, payment_type,
                amount_stars, amount_coins, status
            )
            VALUES ($1, $2, $3, $4, $5, $6, 'pending')
            RETURNING *
            "#
        )
            .bind(payment_id)
            .bind(user_id)
            .bind(telegram_id)
            .bind(payment_type_str)
            .bind(amount_stars)
            .bind(amount_coins)
            .fetch_one(&self.pool)
            .await?;

        Ok(payment)
    }

    /// Найти платеж по payment_id
    pub async fn find_by_payment_id(&self, payment_id: &str) -> Result<Option<Payment>, sqlx::Error> {
        let payment = sqlx::query_as::<_, Payment>(
            "SELECT * FROM payments WHERE payment_id = $1"
        )
            .bind(payment_id)
            .fetch_optional(&self.pool)
            .await?;

        Ok(payment)
    }

    /// 🚨 КРИТИЧНО: Обновить статус платежа через ТРАНЗАКЦИЮ
    ///
    /// Почему транзакция? Мы должны:
    /// 1. Обновить статус платежа
    /// 2. Начислить монеты пользователю
    /// 3. Записать в audit_log
    /// Если что-то упадет — всё откатится
    pub async fn mark_as_paid(
        &self,
        payment_id: &str,
        telegram_charge_id: &str,
        telegram_payment_id: &str,
    ) -> Result<Payment, sqlx::Error> {
        let mut tx = self.pool.begin().await?;

        // 1. Обновляем статус платежа
        let payment = sqlx::query_as::<_, Payment>(
            r#"
            UPDATE payments
            SET
                status = 'paid',
                telegram_charge_id = $2,
                telegram_payment_id = $3,
                paid_at = NOW()
            WHERE payment_id = $1
            RETURNING *
            "#
        )
            .bind(payment_id)
            .bind(telegram_charge_id)
            .bind(telegram_payment_id)
            .fetch_one(&mut *tx)
            .await?;

        // 2. Начисляем монеты пользователю (если это покупка монет)
        if payment.payment_type.contains("BuyCoins") {
            sqlx::query(
                r#"
                UPDATE users
                SET balance_coins = balance_coins + $2
                WHERE id = $1
                "#
            )
                .bind(payment.user_id)
                .bind(payment.amount_coins)
                .execute(&mut *tx)
                .await?;
        }

        // 3. Записываем в audit_log (для безопасности)
        sqlx::query(
            r#"
            INSERT INTO audit_log (user_id, action, amount, currency, metadata)
            VALUES ($1, 'payment_received', $2, 'stars', $3)
            "#
        )
            .bind(payment.user_id)
            .bind(payment.amount_stars)
            .bind(serde_json::json!({
            "payment_id": payment.payment_id,
            "telegram_charge_id": telegram_charge_id,
        }))
            .execute(&mut *tx)
            .await?;

        tx.commit().await?;

        Ok(payment)
    }

    /// Получить историю платежей пользователя
    pub async fn get_user_payments(
        &self,
        user_id: i64,
        limit: i64,
    ) -> Result<Vec<Payment>, sqlx::Error> {
        let payments = sqlx::query_as::<_, Payment>(
            r#"
            SELECT * FROM payments
            WHERE user_id = $1
            ORDER BY created_at DESC
            LIMIT $2
            "#
        )
            .bind(user_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?;

        Ok(payments)
    }
}