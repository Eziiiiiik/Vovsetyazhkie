// src/modules/tap/mod.rs
pub mod models;
pub mod repository;
pub mod routes;
pub mod service;

use sqlx::PgPool;
use crate::modules::user::service::UserService;

pub use routes::*;
pub use service::TapService;

pub fn create_tap_service(pool: PgPool, user_service: UserService) -> TapService {
    TapService::new(pool, user_service)
}