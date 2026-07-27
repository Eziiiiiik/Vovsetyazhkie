// src/modules/payment/models.rs
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentType {
    BuyCoins,
    BuyBooster,
    BuySkin,
    StarPass,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PaymentStatus {
    Pending,
    Paid,
    Failed,
    Refunded,
}

#[derive(Debug, Deserialize)]
pub struct CreatePaymentRequest {
    pub payment_type: PaymentType,
    pub amount_stars: i32,
}

#[derive(Debug, Serialize)]
pub struct CreatePaymentResponse {
    pub payment_id: String,
    pub invoice_url: String,
    pub amount_stars: i32,
    pub description: String,
}

#[derive(Debug, Clone, FromRow)]
pub struct Payment {
    pub id: i64,
    pub payment_id: String,
    pub user_id: i64,
    pub telegram_id: i64,
    pub payment_type: String,
    pub amount_stars: i32,
    pub amount_coins: i64,
    pub status: String,
    pub telegram_charge_id: Option<String>,
    pub telegram_payment_id: Option<String>,
    pub created_at: chrono::NaiveDateTime,
    pub paid_at: Option<chrono::NaiveDateTime>,
}

// ==========================================
// WEBHOOK STRUCTS (ТОЛЬКО ОДНА ВЕРСИЯ КАЖДОЙ!)
// ==========================================

#[derive(Debug, Deserialize)]
pub struct TelegramWebhook {
    pub update_id: i64,
    pub pre_checkout_query: Option<TelegramPreCheckoutQuery>,
    pub message: Option<TelegramMessage>,
}

#[derive(Debug, Deserialize)]
pub struct TelegramPreCheckoutQuery {
    pub id: String,
    pub from: TelegramUserPayload,
    pub currency: String,
    pub total_amount: i32,
    pub invoice_payload: String,
}

#[derive(Debug, Deserialize)]
pub struct TelegramUserPayload {
    pub id: i64,
    pub is_bot: bool,
    pub first_name: String,
}

#[derive(Debug, Deserialize)]
pub struct TelegramMessage {
    pub message_id: i64,
    pub from: TelegramUserPayload,
    pub successful_payment: Option<TelegramSuccessfulPayment>,
}

#[derive(Debug, Deserialize)]
pub struct TelegramSuccessfulPayment {
    pub currency: String,
    pub total_amount: i32,
    pub invoice_payload: String,
    pub telegram_payment_charge_id: String,
    pub provider_payment_charge_id: String,
}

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