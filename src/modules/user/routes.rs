// src/modules/user/routes.rs
use axum::{
    extract::{Extension, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use super::service::UserService;
use super::models::TelegramUser;

/// GET /api/user/profile
/// Получить профиль текущего пользователя
pub async fn get_profile(
    State(user_service): State<UserService>,
    Extension(telegram_user): Extension<TelegramUser>,
) -> Result<impl IntoResponse, StatusCode> {
    // Сначала гарантируем, что пользователь создан
    let _ = user_service.get_or_create_user(&telegram_user).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // Получаем профиль (с ленивой регенерацией энергии)
    let profile = user_service.get_profile(telegram_user.id).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(profile))
}

/// Структура для запроса на тап
#[derive(Debug, Deserialize)]
pub struct TapRequest {
    pub taps_count: i32, // сколько тапов сделал (защита от читеров — ограничим)
}

/// POST /api/user/tap
/// Обработать тапы (вызывается из модуля tap, но роут здесь для примера)
pub async fn process_tap(
    State(user_service): State<UserService>,
    Extension(telegram_user): Extension<TelegramUser>,
    Json(payload): Json<TapRequest>,
) -> Result<impl IntoResponse, StatusCode> {
    // 1. Находим/создаем пользователя
    let user = user_service.get_or_create_user(&telegram_user).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 2. Защита от читеров: максимум 10 тапов за запрос
    let taps = payload.taps_count.min(10);

    // 3. Считаем, сколько энергии добавить
    let energy_gained = taps as i64 * user.energy_per_tap as i64;

    // 4. Добавляем энергию (но не больше max_energy — это учтется в update_balance)
    let updated_user = user_service.update_balance(user.id, 0, energy_gained).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 5. Добавляем XP за тапы (1 XP за 10 тапов)
    let xp_gained = (taps / 10) as i64;
    let (_user, level_up_result) = user_service.add_xp_and_check_level_up(user.id, xp_gained).await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    // 6. Возвращаем результат
    Ok(Json(serde_json::json!({
        "new_energy": updated_user.balance_energy,
        "energy_gained": energy_gained,
        "xp_gained": xp_gained,
        "level_up": level_up_result,
    })))
}