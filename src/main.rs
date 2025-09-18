use ledger_api::routes;
use tracing_subscriber;

#[tokio::main]
async fn main() {
    // Initialize tracing for logging
    tracing_subscriber::fmt::init();

    let app = routes::create_routes();

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();
    
    println!("🚀 Server running on http://localhost:3000");
    println!("📋 Health check available at http://localhost:3000/health");
    
    axum::serve(listener, app).await.unwrap();
}