// src/modules/auth/middleware.rs
use axum::{
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};
use super::service::AuthService;
use super::models::TelegramUser;

/// Middleware для проверки initData
///
/// Как это работает:
/// 1. Извлекает initData из заголовка X-Telegram-Init-Data
/// 2. Проверяет подпись через AuthService
/// 3. Добавляет TelegramUser в контекст запроса
/// 4. Передает запрос дальше к handler'у
pub async fn auth_middleware<B>(
    State(auth_service): State<AuthService>,
    mut req: Request<B>,
    next: Next<B>,
) -> Result<Response, StatusCode> {
    // 1. Достаем initData из заголовков
    let init_data = req
        .headers()
        .get("X-Telegram-Init-Data")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // 2. Проверяем подпись и извлекаем пользователя
    let user = auth_service
        .verify_and_extract_user(init_data)
        .map_err(|e| {
            tracing::warn!("Auth failed: {}", e);
            StatusCode::UNAUTHORIZED
        })?;

    // 3. Добавляем пользователя в контекст запроса
    // Теперь handler'ы могут достать его через Extension<TelegramUser>
    req.extensions_mut().insert(user);

    // 4. Передаем запрос дальше
    Ok(next.run(req).await)
}