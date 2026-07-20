// src/modules/auth/models.rs
use serde::{Deserialize, Serialize};

/// Данные пользователя из Telegram initData
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelegramUser {
    pub id: i64,
    pub is_bot: bool,
    pub first_name: String,
    pub last_name: Option<String>,
    pub username: Option<String>,
    pub language_code: Option<String>,
}

/// Полный initData (все поля, которые Telegram может прислать)
#[derive(Debug, Clone, Deserialize)]
pub struct InitData {
    pub query_id: Option<String>,
    pub user: Option<TelegramUser>,
    pub receiver: Option<TelegramUser>,
    pub chat: Option<Chat>,
    pub chat_type: Option<String>,
    pub chat_instance: Option<String>,
    pub start_param: Option<String>,
    pub can_send_after: Option<i64>,
    pub auth_date: i64,
    pub hash: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Chat {
    pub id: i64,
    pub chat_type: String,
    pub title: Option<String>,
    pub username: Option<String>,
    pub photo_url: Option<String>,
}

/// Ошибки аутентификации
#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    #[error("Missing initData header")]
    MissingInitData,

    #[error("Invalid initData format")]
    InvalidFormat,

    #[error("Invalid signature")]
    InvalidSignature,

    #[error("InitData expired (auth_date too old)")]
    Expired,

    #[error("Missing user data")]
    MissingUser,

    #[error("User is a bot")]
    UserIsBot,
}