mod api;
mod blocklist;
mod config;
mod error;
mod models;

use crate::api::{create_cors_layer, routes::create_routes};
use crate::blocklist::BlocklistManager;
use crate::config::AppConfig;
use axum::Router;
use std::sync::Arc;
use tokio::net::TcpListener;
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;
use tracing::{info, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "hagezi_api=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("Starting HaGeZi API server...");

    // Load configuration
    let config = AppConfig::load().unwrap_or_else(|e| {
        warn!("Failed to load config, using defaults: {}", e);
        AppConfig::default()
    });

    info!("Configuration loaded successfully");
    info!("Server will bind to {}:{}", config.server.host, config.server.port);

    // Create blocklist manager
    let manager = Arc::new(BlocklistManager::new(config.clone()));

    // Test connectivity
    if let Err(e) = manager.fetcher.test_connectivity().await {
        warn!("Connectivity test failed: {}", e);
    } else {
        info!("Connectivity test passed");
    }

    // Build the application with middleware
    let app = Router::new()
        .merge(create_routes())
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(create_cors_layer()),
        )
        .with_state(manager);

    // Create listener
    let bind_addr = format!("{}:{}", config.server.host, config.server.port);
    let listener = TcpListener::bind(&bind_addr).await?;
    
    info!("🚀 Server running on http://{}", bind_addr);
    info!("📚 API documentation available at http://{}/api/status", bind_addr);
    info!("🏥 Health check available at http://{}/health", bind_addr);

    // Start the server
    axum::serve(listener, app).await?;

    Ok(())
}
