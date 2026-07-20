// src/modules/payment/service.rs
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;
use super::models::*;
use super::repository::PaymentRepository;
use super::telegram_api::TelegramApi;
use crate::modules::user::service::UserService;

#[derive(Clone)]
pub struct PaymentService {
    repository: Arc<PaymentRepository>,
    telegram_api: Arc<TelegramApi>,
    user_service: UserService,
}

impl PaymentService {
    pub fn new(pool: PgPool, bot_token: String, user_service: UserService) -> Self {
        Self {
            repository: Arc::new(PaymentRepository::new(pool)),
            telegram_api: Arc::new(TelegramApi::new(bot_token)),
            user_service,
        }
    }

    /// 🛒 Создать платеж (клиент нажал "Купить")
    pub async fn create_payment(
        &self,
        telegram_id: i64,
        request: CreatePaymentRequest,
    ) -> Result<CreatePaymentResponse, PaymentError> {
        // 1. Валидация
        if request.amount_stars <= 0 {
            return Err(PaymentError::InvalidAmount);
        }

        // 2. Получаем или создаем пользователя
        let tg_user = crate::modules::user::models::TelegramUser {
            id: telegram_id,
            username: None,
            first_name: None,
            last_name: None,
        };
        let user = self.user_service.get_or_create_user(&tg_user).await
            .map_err(|_| PaymentError::DatabaseError(sqlx::Error::RowNotFound))?;

        // 3. Генерируем уникальный payment_id
        let payment_id = Uuid::new_v4().to_string();

        // 4. Считаем, сколько монет получим (курс: 1 Star = 10 монет)
        let amount_coins = match request.payment_type {
            PaymentType::BuyCoins => request.amount_stars as i64 * 10,
            _ => 0, // Для других типов монеты не начисляем
        };

        // 5. Создаем запись в БД (статус: pending)
        let payment = self.repository.create_payment(
            &payment_id,
            user.id,
            telegram_id,
            &request.payment_type,
            request.amount_stars,
            amount_coins,
        ).await?;

        // 6. Создаем invoice link через Telegram API
        let (title, description) = self.get_payment_description(&request.payment_type, amount_coins);

        let invoice_url = self.telegram_api.create_invoice_link(
            &title,
            &description,
            &payment_id,  // Передаем payment_id как payload
            request.amount_stars,
        ).await?;

        tracing::info!(
            "Created payment: id={}, user={}, stars={}",
            payment_id, telegram_id, request.amount_stars
        );

        Ok(CreatePaymentResponse {
            payment_id,
            invoice_url,
            amount_stars: request.amount_stars,
            description,
        })
    }

    /// 💰 Обработать pre-checkout query (клиент нажал "Оплатить")
    ///
    /// Telegram отправляет этот запрос, когда клиент подтверждает оплату.
    /// Мы должны ответить в течение 10 секунд, иначе платеж отменится.
    pub async fn handle_pre_checkout(
        &self,
        query: TelegramPreCheckoutQuery,
    ) -> Result<(), PaymentError> {
        let payment_id = &query.invoice_payload;

        // Проверяем, что платеж существует
        let payment = self.repository.find_by_payment_id(payment_id).await?
            .ok_or(PaymentError::PaymentNotFound)?;

        // Проверяем, что сумма совпадает
        if payment.amount_stars != query.total_amount {
            tracing::error!(
                "Amount mismatch: expected {}, got {}",
                payment.amount_stars, query.total_amount
            );
            self.telegram_api.answer_pre_checkout_query(
                &query.id,
                false,
                Some("Price has changed"),
            ).await?;
            return Err(PaymentError::InvalidAmount);
        }

        // Подтверждаем, что готовы принять платеж
        self.telegram_api.answer_pre_checkout_query(&query.id, true, None).await?;

        tracing::info!("Pre-checkout approved for payment: {}", payment_id);
        Ok(())
    }

    /// ✅ Обработать успешный платеж (webhook от Telegram)
    ///
    /// Это вызывается, когда платеж успешно завершен.
    /// Здесь мы начисляем монеты и обновляем статус.
    pub async fn handle_successful_payment(
        &self,
        telegram_id: i64,
        payment_data: TelegramSuccessfulPayment,
    ) -> Result<(), PaymentError> {
        let payment_id = &payment_data.invoice_payload;

        // 1. Находим платеж
        let payment = self.repository.find_by_payment_id(payment_id).await?
            .ok_or(PaymentError::PaymentNotFound)?;

        // 2. Проверяем, что платеж еще не обработан (идемпотентность)
        if payment.status == "paid" {
            tracing::warn!("Payment already processed: {}", payment_id);
            return Err(PaymentError::PaymentAlreadyProcessed);
        }

        // 3. Проверяем, что telegram_id совпадает (защита от подделки)
        if payment.telegram_id != telegram_id {
            tracing::error!(
                "Telegram ID mismatch: expected {}, got {}",
                payment.telegram_id, telegram_id
            );
            return Err(PaymentError::InvalidAmount);
        }

        // 4. Помечаем как оплаченный (внутри транзакции начисляем монеты)
        self.repository.mark_as_paid(
            payment_id,
            &payment_data.telegram_payment_charge_id,
            &payment_data.provider_payment_charge_id,
        ).await?;

        tracing::info!(
            "Payment successful: id={}, user={}, stars={}",
            payment_id, telegram_id, payment.amount_stars
        );

        Ok(())
    }

    /// Получить описание платежа для Telegram
    fn get_payment_description(&self, payment_type: &PaymentType, amount_coins: i64) -> (String, String) {
        match payment_type {
            PaymentType::BuyCoins => (
                format!("{} монет", amount_coins),
                format!("Покупка {} игровых монет", amount_coins),
            ),
            PaymentType::BuyBooster => (
                "Бустер x2".to_string(),
                "Удвоение выигрышей на 1 час".to_string(),
            ),
            PaymentType::BuySkin => (
                "Скин персонажа".to_string(),
                "Эксклюзивный скин для вашего персонажа".to_string(),
            ),
            PaymentType::StarPass => (
                "Star Pass".to_string(),
                "Сезонный пропуск с эксклюзивными наградами".to_string(),
            ),
        }
    }
}