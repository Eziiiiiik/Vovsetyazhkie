// src/modules/payment/routes.rs
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use crate::AppState; // <-- 1. Импортируем AppState
use crate::modules::auth::TelegramUser;
use super::models::*;

/// POST /api/payment/create
pub async fn create_payment(
    State(state): State<AppState>, // <-- 2. Принимаем AppState
    Extension(user): Extension<TelegramUser>,
    Json(payload): Json<CreatePaymentRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    // 3. Используем state.payment_service
    match state.payment_service.create_payment(user.id, payload).await {
        Ok(result) => Ok(Json(result)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}

/// POST /api/payment/webhook
pub async fn webhook(
    State(state): State<AppState>, // <-- То же самое здесь
    Json(payload): Json<crate::modules::payment::models::TelegramWebhook>,
) -> Result<impl IntoResponse, StatusCode> {
    if let Some(pre_checkout) = payload.pre_checkout_query {
        let _ = state.payment_service.handle_pre_checkout(pre_checkout).await;
    }

    if let Some(message) = payload.message {
        if let Some(successful_payment) = message.successful_payment {
            let _ = state.payment_service
                .handle_successful_payment(message.from.id, successful_payment)
                .await;
        }
    }

    Ok(StatusCode::OK)
}