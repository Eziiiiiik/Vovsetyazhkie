// src/modules/auth/middleware.rs
use axum::{
    extract::State,
    http::{Request, StatusCode},
    middleware::Next, // <-- БЕЗ <B>
    response::Response,
};
use hmac::{Hmac, Mac, KeyInit};
use sha2::Sha256;
use crate::modules::auth::service::AuthService;
use crate::modules::auth::models::TelegramUser;

type HmacSha256 = Hmac<Sha256>;

pub async fn auth_middleware(
    State(auth_service): State<AuthService>,
    mut req: Request<axum::body::Body>,
    next: Next,
) -> Result<Response, StatusCode> {
    let init_data = req
        .headers()
        .get("X-Telegram-Init-Data")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    let user = auth_service
        .verify_and_extract_user(init_data)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    req.extensions_mut().insert(user);
    Ok(next.run(req).await) // <-- Axum 0.8 сам разберется
}