// src/modules/payment/mod.rs
pub mod models;
pub mod repository;
pub mod routes;
pub mod service;
pub mod telegram_api;

use sqlx::PgPool;
use crate::modules::user::service::UserService;

pub use routes::*;
pub use service::PaymentService;

pub fn create_payment_service(pool: PgPool, bot_token: String, user_service: UserService) -> PaymentService {
    PaymentService::new(pool, bot_token, user_service)
}