// src/modules/tap/mod.rs
pub mod models;
pub mod repository;
pub mod routes;
pub mod service;

use sqlx::PgPool;
use crate::modules::user::service::UserService;
use crate::modules::character::service::CharacterService; // <-- ДОБАВЛЕНО

pub use routes::*;
pub use service::TapService;

// <-- ТЕПЕРЬ 3 АРГУМЕНТА
pub fn create_tap_service(
    pool: PgPool,
    user_service: UserService,
    character_service: CharacterService,
) -> TapService {
    TapService::new(pool, user_service, character_service)
}