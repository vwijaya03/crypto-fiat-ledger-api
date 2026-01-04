use std::sync::Arc;

use riven_api::{db::repository::user_repository::UserRepository, routes};
use tracing_subscriber;
use dotenvy::dotenv;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() {
    // Load environment variables
    dotenv().ok();

    // Initialize tracing for logging
    tracing_subscriber::fmt::init();

    // Get database URL from environment
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set in .env file");

    // Create connection pool
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to connect to database");

    let secret_key = std::env::var("SECRET_KEY")
        .expect("SECRET_KEY must be set in .env file");

    // // Create repository (your concrete repo)
    // let user_repo = Arc::new(UserRepository {
    //     pool: Arc::new(pool.clone()),        // repository also needs pool
    //     secret_key: Arc::new(secret_key.clone()),      // or Arc if you prefer
    // });

    let app_state = riven_api::state::AppState {
        pool: Arc::new(pool),
        secret_key: Arc::new(secret_key),
    };
    let app = routes::create_routes().with_state(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();
    
    println!("🚀 Server running on http://localhost:3000");
    println!("📋 Health check available at http://localhost:3000/health");
    
    axum::serve(listener, app).await.unwrap();
}