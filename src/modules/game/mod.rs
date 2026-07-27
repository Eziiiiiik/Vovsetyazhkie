// src/modules/game/mod.rs
pub mod models;
pub mod repository;
pub mod routes;
pub mod service;

use sqlx::PgPool;
use crate::modules::user::service::UserService;
use crate::modules::character::service::CharacterService; // <-- ДОБАВЛЕНО

pub use routes::*;
pub use service::GameService;


pub fn create_game_service(
    pool: PgPool,
    user_service: UserService,
    character_service: CharacterService,
) -> GameService {
    GameService::new(pool, user_service, character_service)
}