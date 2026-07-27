// src/modules/user/routes.rs
use axum::{extract::{Extension, State}, http::StatusCode, response::IntoResponse, Json};
use crate::AppState;
use crate::modules::auth::TelegramUser;

pub async fn get_profile(
    State(state): State<AppState>,
    Extension(user): Extension<TelegramUser>,
) -> Result<impl IntoResponse, StatusCode> {
    match state.user_service.get_profile(user.id).await {
        Ok(profile) => Ok(Json(profile)),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}