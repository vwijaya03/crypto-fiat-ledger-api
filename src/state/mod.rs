use sqlx::PgPool;
use std::sync::Arc;
use redis::Client;

#[derive(Clone)]
pub struct AppState {
    pub pool: Arc<PgPool>,
    pub secret_key: Arc<String>,
    pub redis: Arc<Client>,
}