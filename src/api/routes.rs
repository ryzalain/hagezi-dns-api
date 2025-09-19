use crate::api::handlers::*;
use crate::api::{health_check, not_found};
use axum::{
    routing::{get, post},
    Router,
};

pub fn create_routes() -> Router<AppState> {
    Router::new()
        // Health check
        .route("/health", get(health_check))
        
        // API status
        .route("/api/status", get(get_status))
        
        // Main blocklist endpoints
        .route("/api/blocklist/:level/:format", get(get_blocklist))
        .route("/api/blocklist/:level/:format/info", get(get_blocklist_info))
        
        // Special lists
        .route("/api/special/:special/:format", get(get_special_list))
        
        // Pi-hole specific endpoints
        .route("/api/pihole/:level", get(get_pihole_blocklist))
        .route("/api/pihole/:level/info", get(get_pihole_info))
        
        // Compilation endpoint
        .route("/api/compile", post(compile_blocklists))
        
        // Cache management
        .route("/api/cache/stats", get(get_cache_stats))
        .route("/api/cache/clear", post(clear_cache))
        
        // Catch-all for 404s
        .fallback(not_found)
}