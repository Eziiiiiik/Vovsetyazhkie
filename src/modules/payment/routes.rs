// src/modules/payment/routes.rs
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use super::models::*;
use super::service::PaymentService;
use crate::modules::user::models::TelegramUser;

/// POST /api/payment/create
/// Создать платеж (клиент нажал "Купить")
pub async fn create_payment(
    State(payment_service): State<PaymentService>,
    Extension(telegram_user): Extension<TelegramUser>,
    Json(payload): Json<CreatePaymentRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    match payment_service.create_payment(telegram_user.id, payload).await {
        Ok(result) => Ok(Json(result)),
        Err(e) => {
            tracing::error!("Create payment failed: {}", e);
            Err(StatusCode::INTERNAL_SERVER_ERROR)
        }
    }
}

/// POST /api/payment/webhook
/// Webhook от Telegram (когда платеж прошел)
///
/// ⚠️ ВАЖНО: Этот роут НЕ должен требовать initData!
/// Telegram отправляет webhook от своего имени, а не от пользователя.
#[derive(Debug, Deserialize)]
pub struct TelegramWebhook {
    pub update_id: i64,
    pub pre_checkout_query: Option<TelegramPreCheckoutQuery>,
    pub message: Option<TelegramMessage>,
}

#[derive(Debug, Deserialize)]
pub struct TelegramMessage {
    pub message_id: i64,
    pub from: TelegramUser,
    pub successful_payment: Option<TelegramSuccessfulPayment>,
}

pub async fn webhook(
    State(payment_service): State<PaymentService>,
    Json(payload): Json<TelegramWebhook>,
) -> Result<impl IntoResponse, StatusCode> {
    // Обрабатываем pre-checkout query
    if let Some(pre_checkout) = payload.pre_checkout_query {
        if let Err(e) = payment_service.handle_pre_checkout(pre_checkout).await {
            tracing::error!("Pre-checkout failed: {}", e);
        }
    }

    // Обрабатываем успешный платеж
    if let Some(message) = payload.message {
        if let Some(successful_payment) = message.successful_payment {
            if let Err(e) = payment_service
                .handle_successful_payment(message.from.id, successful_payment)
                .await
            {
                tracing::error!("Successful payment handling failed: {}", e);
            }
        }
    }

    // Всегда возвращаем 200 OK (иначе Telegram будет重试)
    Ok(StatusCode::OK)
}