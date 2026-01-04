use axum::{Router, routing::post};
use crate::handlers::auth;
use crate::state::AppState;

pub fn auth_router() -> Router<AppState> {
    Router::new()
        .route("/signup", post(auth::sign_up))
        // .route("/login", post(auth::login)) // Add later
}