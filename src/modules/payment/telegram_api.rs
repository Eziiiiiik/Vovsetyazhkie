// src/modules/payment/telegram_api.rs
use reqwest::Client;
use serde::{Deserialize, Serialize};
use super::models::PaymentError;

pub struct TelegramApi {
    bot_token: String,
    client: Client,
}

#[derive(Debug, Serialize)]
struct CreateInvoiceLinkRequest {
    title: String,
    description: String,
    payload: String,
    currency: String,
    prices: Vec<LabeledPrice>,
}

#[derive(Debug, Serialize)]
struct LabeledPrice {
    label: String,
    amount: i32,
}

#[derive(Debug, Deserialize)]
struct TelegramResponse<T> {
    ok: bool,
    result: Option<T>,
    description: Option<String>,
}

impl TelegramApi {
    pub fn new(bot_token: String) -> Self {
        Self {
            bot_token,
            client: Client::new(),
        }
    }

    /// Создать ссылку на оплату (invoice)
    ///
    /// Документация: https://core.telegram.org/bots/api#createinvoicelink
    pub async fn create_invoice_link(
        &self,
        title: &str,
        description: &str,
        payload: &str,  // Наш payment_id
        amount_stars: i32,
    ) -> Result<String, PaymentError> {
        let url = format!(
            "https://api.telegram.org/bot{}/createInvoiceLink",
            self.bot_token
        );

        let request = CreateInvoiceLinkRequest {
            title: title.to_string(),
            description: description.to_string(),
            payload: payload.to_string(),
            currency: "XTR".to_string(),  // Telegram Stars
            prices: vec![LabeledPrice {
                label: "Total".to_string(),
                amount: amount_stars,
            }],
        };

        let response = self
            .client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| PaymentError::TelegramApiError(e.to_string()))?;

        let telegram_response: TelegramResponse<String> = response
            .json()
            .await
            .map_err(|e| PaymentError::TelegramApiError(e.to_string()))?;

        if telegram_response.ok {
            Ok(telegram_response.result.unwrap())
        } else {
            Err(PaymentError::TelegramApiError(
                telegram_response.description.unwrap_or_else(|| "Unknown error".to_string()),
            ))
        }
    }

    /// Подтвердить pre-checkout query (когда клиент нажал "Оплатить")
    ///
    /// Это нужно вызвать в течение 10 секунд после получения pre_checkout_query
    pub async fn answer_pre_checkout_query(
        &self,
        pre_checkout_query_id: &str,
        ok: bool,
        error_message: Option<&str>,
    ) -> Result<(), PaymentError> {
        let url = format!(
            "https://api.telegram.org/bot{}/answerPreCheckoutQuery",
            self.bot_token
        );

        let mut body = serde_json::json!({
            "pre_checkout_query_id": pre_checkout_query_id,
            "ok": ok,
        });

        if let Some(err) = error_message {
            body["error_message"] = serde_json::Value::String(err.to_string());
        }

        self.client
            .post(&url)
            .json(&body)
            .send()
            .await
            .map_err(|e| PaymentError::TelegramApiError(e.to_string()))?;

        Ok(())
    }
}