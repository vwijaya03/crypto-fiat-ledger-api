pub mod health;
pub mod auth;
// pub mod accounts;
// pub mod transactions;

use axum::Router;
use crate::state::AppState;

pub fn create_routes() -> Router<AppState> {
    Router::new()
        .merge(health::health_router())
        .merge(auth::auth_router())
        // .merge(accounts::accounts_router())
        // .merge(transactions::transactions_router())
}