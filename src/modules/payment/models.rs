// src/modules/payment/models.rs
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

/// Тип платежа
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentType {
    BuyCoins,        // Покупка монет за Stars
    BuyBooster,      // Покупка бустера (x2 на час)
    BuySkin,         // Покупка скина персонажа
    StarPass,        // Сезонный пропуск
}

/// Статус платежа
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Pending,         // Создан, ожидает оплаты
    Paid,            // Оплачен
    Failed,          // Ошибка
    Refunded,        // Возврат
}

/// Запрос на создание платежа (от клиента)
#[derive(Debug, Deserialize)]
pub struct CreatePaymentRequest {
    pub payment_type: PaymentType,
    pub amount_stars: i32,  // сколько Stars хочет заплатить
}

/// Ответ с информацией о платеже
#[derive(Debug, Serialize)]
pub struct CreatePaymentResponse {
    pub payment_id: String,
    pub invoice_url: String,  // Ссылка на оплату в Telegram
    pub amount_stars: i32,
    pub description: String,
}

/// Платеж в базе данных
#[derive(Debug, Clone, FromRow)]
pub struct Payment {
    pub id: i64,
    pub payment_id: String,           // Уникальный ID платежа (UUID)
    pub user_id: i64,
    pub telegram_id: i64,
    pub payment_type: String,
    pub amount_stars: i32,
    pub amount_coins: i64,            // Сколько монет получим (если BuyCoins)
    pub status: String,
    pub telegram_charge_id: Option<String>,  // ID от Telegram (после оплаты)
    pub telegram_payment_id: Option<String>, // ID платежа от Telegram
    pub created_at: chrono::NaiveDateTime,
    pub paid_at: Option<chrono::NaiveDateTime>,
}

/// Webhook от Telegram (когда платеж прошел)
#[derive(Debug, Deserialize)]
pub struct TelegramPreCheckoutQuery {
    pub id: String,                    // ID запроса
    pub from: TelegramUser,            // Кто платит
    pub currency: String,              // "XTR" (Telegram Stars)
    pub total_amount: i32,             // Сумма в Stars
    pub invoice_payload: String,       // Наш payment_id
}

#[derive(Debug, Deserialize)]
pub struct TelegramUser {
    pub id: i64,
    pub is_bot: bool,
    pub first_name: String,
}

/// Webhook от Telegram (когда платеж успешно завершен)
#[derive(Debug, Deserialize)]
pub struct TelegramSuccessfulPayment {
    pub currency: String,
    pub total_amount: i32,
    pub invoice_payload: String,       // Наш payment_id
    pub telegram_payment_charge_id: String,
    pub provider_payment_charge_id: String,
}

/// Ошибки платежей
#[derive(Debug, thiserror::Error)]
pub enum PaymentError {
    #[error("Invalid payment type")]
    InvalidPaymentType,

    #[error("Payment not found")]
    PaymentNotFound,

    #[error("Payment already processed")]
    PaymentAlreadyProcessed,

    #[error("Invalid amount")]
    InvalidAmount,

    #[error("Telegram API error: {0}")]
    TelegramApiError(String),

    #[error("Database error: {0}")]
    DatabaseError(#[from] sqlx::Error),
}