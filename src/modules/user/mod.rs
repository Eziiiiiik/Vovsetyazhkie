// src/modules/user/mod.rs
pub mod models;
pub mod repository;
pub mod routes;
pub mod service;

use sqlx::PgPool;

pub use routes::*;
pub use service::UserService;

pub fn create_user_service(pool: PgPool) -> UserService {
    UserService::new(pool)
}