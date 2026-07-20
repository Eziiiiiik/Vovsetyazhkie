// src/shared/database.rs
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

pub async fn create_pool(database_url: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(50) // Максимум 50 подключений
        .connect(database_url)
        .await
        .expect("Failed to create database pool")
}