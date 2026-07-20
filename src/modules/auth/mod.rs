// src/modules/auth/mod.rs
pub mod middleware;
pub mod models;
pub mod service;

pub use middleware::auth_middleware;
pub use models::TelegramUser;
pub use service::AuthService;

pub fn create_auth_service(bot_token: String) -> AuthService {
    AuthService::new(bot_token)
}