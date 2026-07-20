// src/modules/character/mod.rs
pub mod config;
pub mod models;
pub mod repository;
pub mod routes;
pub mod service;

use sqlx::PgPool;

pub use routes::*;
pub use service::CharacterService;

pub fn create_character_service(pool: PgPool) -> CharacterService {
    CharacterService::new(pool)
}