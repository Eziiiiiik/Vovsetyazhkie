// src/shared/middleware/auth.rs
use axum::{
    extract::State,
    http::{Request, StatusCode},
    middleware::Next,
    response::Response,
};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::HashMap;

type HmacSha256 = Hmac<Sha256>;

pub async fn auth_middleware<B>(
    State(bot_token): State<String>,
    mut req: Request<B>,
    next: Next<B>,
) -> Result<Response, StatusCode> {
    // 1. Достаем initData из заголовков
    let init_data = req
        .headers()
        .get("X-Telegram-Init-Data")
        .and_then(|v| v.to_str().ok())
        .ok_or(StatusCode::UNAUTHORIZED)?;

    // 2. Проверяем подпись
    let user_id = verify_init_data(init_data, &bot_token)
        .map_err(|_| StatusCode::UNAUTHORIZED)?;

    // 3. Добавляем user_id в контекст запроса
    req.extensions_mut().insert(user_id);

    // 4. Передаем запрос дальше
    Ok(next.run(req).await)
}

fn verify_init_data(init_data: &str, bot_token: &str) -> Result<i64, &'static str> {
    // Парсим query string
    let params: HashMap<&str, &str> = init_data
        .split('&')
        .filter_map(|s| {
            let mut parts = s.splitn(2, '=');
            Some((parts.next()?, parts.next()?))
        })
        .collect();

    let received_hash = params.get("hash").ok_or("Missing hash")?;

    // Собираем data_check_string (все поля кроме hash, отсортированные по алфавиту)
    let mut data_check: Vec<(&str, &str)> = params
        .iter()
        .filter(|(k, _)| *k != "hash")
        .map(|(k, v)| (*k, *v))
        .collect();
    data_check.sort_by_key(|(k, _)| *k);

    let data_check_string = data_check
        .iter()
        .map(|(k, v)| format!("{}={}", k, v))
        .collect::<Vec<_>>()
        .join("\n");

    // Вычисляем HMAC-SHA256
    let secret_key = {
        let mut mac = HmacSha256::new_from_slice(b"WebAppData")
            .map_err(|_| "Invalid key")?;
        mac.update(bot_token.as_bytes());
        mac.finalize().into_bytes()
    };

    let mut mac = HmacSha256::new_from_slice(&secret_key)
        .map_err(|_| "Invalid key")?;
    mac.update(data_check_string.as_bytes());
    let expected_hash = mac.finalize().into_bytes();

    // Сравниваем с полученным хэшем
    let received_hash_bytes = hex::decode(received_hash)
        .map_err(|_| "Invalid hash format")?;

    if expected_hash.as_slice() != received_hash_bytes.as_slice() {
        return Err("Invalid signature");
    }

    // Достаем user_id из поля "user"
    let user_json = params.get("user").ok_or("Missing user data")?;
    let user: serde_json::Value = serde_json::from_str(user_json)
        .map_err(|_| "Invalid user data")?;

    let user_id = user["id"]
        .as_i64()
        .ok_or("Missing user id")?;

    Ok(user_id)
}