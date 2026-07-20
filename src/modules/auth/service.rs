// src/modules/auth/service.rs
use hmac::{Hmac, Mac};
use sha2::Sha256;
use std::collections::HashMap;
use super::models::*;

type HmacSha256 = Hmac<Sha256>;

pub struct AuthService {
    bot_token: String,
}

#[derive(Clone)]
pub struct AuthService {
    bot_token: String,
}

impl AuthService {
    pub fn new(bot_token: String) -> Self {
        Self { bot_token }
    }

impl AuthService {
    pub fn new(bot_token: String) -> Self {
        Self { bot_token }
    }

    /// 🔐 Проверить initData и извлечь пользователя
    ///
    /// Это главный метод аутентификации. Он:
    /// 1. Парсит initData из query string
    /// 2. Проверяет подпись HMAC-SHA256
    /// 3. Проверяет срок действия (auth_date)
    /// 4. Возвращает TelegramUser
    pub fn verify_and_extract_user(&self, init_data_str: &str) -> Result<TelegramUser, AuthError> {
        // 1. Парсим query string в HashMap
        let params = self.parse_init_data(init_data_str)?;

        // 2. Достаем hash (подпись)
        let received_hash = params
            .get("hash")
            .ok_or(AuthError::InvalidFormat)?;

        // 3. Собираем data_check_string
        // Это ВСЕ поля кроме hash, отсортированные по алфавиту, объединенные через \n
        let data_check_string = self.build_data_check_string(&params);

        // 4. Вычисляем ожидаемый hash
        let expected_hash = self.calculate_hmac(&data_check_string)?;

        // 5. Сравниваем с полученным hash
        if !self.compare_hashes(&expected_hash, received_hash)? {
            return Err(AuthError::InvalidSignature);
        }

        // 6. Проверяем срок действия (auth_date не старше 24 часов)
        let auth_date = params
            .get("auth_date")
            .and_then(|s| s.parse::<i64>().ok())
            .ok_or(AuthError::InvalidFormat)?;

        let now = chrono::Utc::now().timestamp();
        let max_age = 24 * 60 * 60; // 24 часа в секундах

        if now - auth_date > max_age {
            return Err(AuthError::Expired);
        }

        // 7. Достаем user data
        let user_json = params
            .get("user")
            .ok_or(AuthError::MissingUser)?;

        let user: TelegramUser = serde_json::from_str(user_json)
            .map_err(|_| AuthError::InvalidFormat)?;

        // 8. Проверяем, что это не бот
        if user.is_bot {
            return Err(AuthError::UserIsBot);
        }

        Ok(user)
    }

    /// Парсить query string в HashMap
    fn parse_init_data(&self, init_data: &str) -> Result<HashMap<String, String>, AuthError> {
        let mut params = HashMap::new();

        for pair in init_data.split('&') {
            let mut parts = pair.splitn(2, '=');
            let key = parts.next().ok_or(AuthError::InvalidFormat)?;
            let value = parts.next().ok_or(AuthError::InvalidFormat)?;

            // URL decode значения
            let decoded_value = urlencoding::decode(value)
                .map_err(|_| AuthError::InvalidFormat)?
                .to_string();

            params.insert(key.to_string(), decoded_value);
        }

        Ok(params)
    }

    /// Собрать data_check_string
    ///
    /// Формула от Telegram:
    /// 1. Взять все поля кроме hash
    /// 2. Отсортировать по алфавиту
    /// 3. Объединить через \n в формате "key=value"
    fn build_data_check_string(&self, params: &HashMap<String, String>) -> String {
        let mut pairs: Vec<(&String, &String)> = params
            .iter()
            .filter(|(k, _)| k.as_str() != "hash")
            .collect();

        // Сортируем по ключам
        pairs.sort_by(|(a, _), (b, _)| a.cmp(b));

        // Объединяем через \n
        pairs
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Вычислить HMAC-SHA256
    ///
    /// Формула от Telegram:
    /// 1. secret_key = HMAC-SHA256("WebAppData", bot_token)
    /// 2. hash = HMAC-SHA256(secret_key, data_check_string)
    fn calculate_hmac(&self, data_check_string: &str) -> Result<String, AuthError> {
        // Шаг 1: Вычисляем secret_key
        let mut mac = HmacSha256::new_from_slice(b"WebAppData")
            .map_err(|_| AuthError::InvalidFormat)?;
        mac.update(self.bot_token.as_bytes());
        let secret_key = mac.finalize().into_bytes();

        // Шаг 2: Вычисляем hash от data_check_string
        let mut mac = HmacSha256::new_from_slice(&secret_key)
            .map_err(|_| AuthError::InvalidFormat)?;
        mac.update(data_check_string.as_bytes());
        let hash_bytes = mac.finalize().into_bytes();

        // Шаг 3: Конвертируем в hex строку
        Ok(hex::encode(hash_bytes))
    }

    /// Безопасное сравнение хэшей (constant-time)
    ///
    /// Почему constant-time? Чтобы предотвратить timing attacks.
    /// Если мы используем обычное ==, злоумышленник может по времени ответа
    /// понять, сколько байт хэша он угадал.
    fn compare_hashes(&self, expected: &str, received: &str) -> Result<bool, AuthError> {
        let expected_bytes = hex::decode(expected)
            .map_err(|_| AuthError::InvalidFormat)?;
        let received_bytes = hex::decode(received)
            .map_err(|_| AuthError::InvalidFormat)?;

        // Constant-time сравнение
        if expected_bytes.len() != received_bytes.len() {
            return Ok(false);
        }

        let mut result = 0u8;
        for (a, b) in expected_bytes.iter().zip(received_bytes.iter()) {
            result |= a ^ b;
        }

        Ok(result == 0)
    }
}