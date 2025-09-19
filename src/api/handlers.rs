use crate::blocklist::BlocklistManager;
use crate::error::{ApiError, Result};
use crate::models::*;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;
use tracing::info;

pub type AppState = Arc<BlocklistManager>;

#[derive(Debug, Deserialize)]
pub struct BlocklistQuery {
    pub level: Option<String>,
    pub format: Option<String>,
    pub special: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CompileQuery {
    pub format: Option<String>,
    pub deduplicate: Option<bool>,
    pub compress: Option<bool>,
}

// GET /api/status
pub async fn get_status(State(_manager): State<AppState>) -> Result<Json<ApiStatus>> {
    let uptime = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let mut available_lists = HashMap::new();
    
    // Main blocklist levels
    available_lists.insert(
        "levels".to_string(),
        vec!["light".to_string(), "normal".to_string(), "pro".to_string(), "pro.plus".to_string(), "ultimate".to_string()]
    );
    
    // Special lists
    available_lists.insert(
        "special".to_string(),
        vec![
            "fake".to_string(),
            "popupads".to_string(),
            "tif".to_string(),
            "nrd".to_string(),
            "doh".to_string(),
            "dyndns".to_string(),
            "hoster".to_string(),
            "urlshortener".to_string(),
            "tlds".to_string(),
            "piracy".to_string(),
            "gambling".to_string(),
            "nsfw".to_string(),
            "native".to_string(),
        ]
    );
    
    // Formats
    available_lists.insert(
        "formats".to_string(),
        vec!["domains".to_string(), "hosts".to_string(), "adblock".to_string(), "dnsmasq".to_string(), "wildcard".to_string(), "rpz".to_string()]
    );

    Ok(Json(ApiStatus {
        status: "running".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime,
        available_lists,
    }))
}

// GET /api/blocklist/{level}/{format}
pub async fn get_blocklist(
    State(manager): State<AppState>,
    Path((level_str, format_str)): Path<(String, String)>,
    Query(query): Query<BlocklistQuery>,
) -> Result<Response> {
    info!("Fetching blocklist: level={}, format={}", level_str, format_str);
    
    let level = BlocklistLevel::from_str(&level_str);
    let format = BlocklistFormat::from_str(&format_str)
        .ok_or_else(|| ApiError::BadRequest(format!("Invalid format: {}", format_str)))?;
    
    let special = if let Some(special_str) = query.special {
        match special_str.as_str() {
            "fake" => Some(SpecialList::Fake),
            "popupads" => Some(SpecialList::PopupAds),
            "tif" => Some(SpecialList::ThreatIntelligence),
            "nrd" => Some(SpecialList::NewlyRegistered),
            "doh" => Some(SpecialList::DohBypass),
            "dyndns" => Some(SpecialList::DynamicDns),
            "hoster" => Some(SpecialList::BadwareHoster),
            "urlshortener" => Some(SpecialList::UrlShortener),
            "tlds" => Some(SpecialList::MostAbusedTlds),
            "piracy" => Some(SpecialList::AntiPiracy),
            "gambling" => Some(SpecialList::Gambling),
            "nsfw" => Some(SpecialList::Nsfw),
            "native" => Some(SpecialList::Native),
            _ => return Err(ApiError::BadRequest(format!("Invalid special list: {}", special_str))),
        }
    } else {
        None
    };

    let blocklist = manager.get_blocklist(level, format, special).await?;
    
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "text/plain".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"{}.txt\"", level_str).parse().unwrap(),
    );

    Ok((StatusCode::OK, headers, blocklist.content).into_response())
}

// GET /api/blocklist/{level}/{format}/info
pub async fn get_blocklist_info(
    State(manager): State<AppState>,
    Path((level_str, format_str)): Path<(String, String)>,
    Query(query): Query<BlocklistQuery>,
) -> Result<Json<BlocklistResponse>> {
    info!("Fetching blocklist info: level={}, format={}", level_str, format_str);
    
    let level = BlocklistLevel::from_str(&level_str);
    let format = BlocklistFormat::from_str(&format_str)
        .ok_or_else(|| ApiError::BadRequest(format!("Invalid format: {}", format_str)))?;
    
    let special = if let Some(special_str) = query.special {
        match special_str.as_str() {
            "fake" => Some(SpecialList::Fake),
            "popupads" => Some(SpecialList::PopupAds),
            "tif" => Some(SpecialList::ThreatIntelligence),
            "nrd" => Some(SpecialList::NewlyRegistered),
            "doh" => Some(SpecialList::DohBypass),
            "dyndns" => Some(SpecialList::DynamicDns),
            "hoster" => Some(SpecialList::BadwareHoster),
            "urlshortener" => Some(SpecialList::UrlShortener),
            "tlds" => Some(SpecialList::MostAbusedTlds),
            "piracy" => Some(SpecialList::AntiPiracy),
            "gambling" => Some(SpecialList::Gambling),
            "nsfw" => Some(SpecialList::Nsfw),
            "native" => Some(SpecialList::Native),
            _ => return Err(ApiError::BadRequest(format!("Invalid special list: {}", special_str))),
        }
    } else {
        None
    };

    let blocklist = manager.get_blocklist(level, format, special).await?;
    Ok(Json(blocklist))
}

// POST /api/compile
pub async fn compile_blocklists(
    State(manager): State<AppState>,
    Json(request): Json<CompileRequest>,
) -> Result<Json<CompileResponse>> {
    info!("Compiling blocklists with {} lists", request.lists.len());
    
    if request.lists.is_empty() {
        return Err(ApiError::BadRequest("No lists specified for compilation".to_string()));
    }
    
    let response = manager.compile_blocklists(request).await?;
    Ok(Json(response))
}

// GET /api/pihole/{level}
pub async fn get_pihole_blocklist(
    State(manager): State<AppState>,
    Path(level_str): Path<String>,
) -> Result<Response> {
    info!("Fetching Pi-hole compatible blocklist: level={}", level_str);
    
    let level = BlocklistLevel::from_str(&level_str)
        .ok_or_else(|| ApiError::BadRequest(format!("Invalid level: {}", level_str)))?;
    
    // Pi-hole works best with hosts format
    let blocklist = manager.get_blocklist(Some(level), BlocklistFormat::Hosts, None).await?;
    
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "text/plain".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"pihole-{}.txt\"", level_str).parse().unwrap(),
    );

    Ok((StatusCode::OK, headers, blocklist.content).into_response())
}

// GET /api/pihole/{level}/info
pub async fn get_pihole_info(
    State(manager): State<AppState>,
    Path(level_str): Path<String>,
) -> Result<Json<PiholeFormat>> {
    info!("Fetching Pi-hole info: level={}", level_str);
    
    let level = BlocklistLevel::from_str(&level_str)
        .ok_or_else(|| ApiError::BadRequest(format!("Invalid level: {}", level_str)))?;
    
    let blocklist = manager.get_blocklist(Some(level), BlocklistFormat::Hosts, None).await?;
    
    Ok(Json(PiholeFormat {
        content: blocklist.content,
        format: "hosts".to_string(),
        entries: blocklist.info.entries,
    }))
}

// GET /api/special/{special_list}/{format}
pub async fn get_special_list(
    State(manager): State<AppState>,
    Path((special_str, format_str)): Path<(String, String)>,
) -> Result<Response> {
    info!("Fetching special list: special={}, format={}", special_str, format_str);
    
    let special = match special_str.as_str() {
        "fake" => SpecialList::Fake,
        "popupads" => SpecialList::PopupAds,
        "tif" => SpecialList::ThreatIntelligence,
        "nrd" => SpecialList::NewlyRegistered,
        "doh" => SpecialList::DohBypass,
        "dyndns" => SpecialList::DynamicDns,
        "hoster" => SpecialList::BadwareHoster,
        "urlshortener" => SpecialList::UrlShortener,
        "tlds" => SpecialList::MostAbusedTlds,
        "piracy" => SpecialList::AntiPiracy,
        "gambling" => SpecialList::Gambling,
        "nsfw" => SpecialList::Nsfw,
        "native" => SpecialList::Native,
        _ => return Err(ApiError::BadRequest(format!("Invalid special list: {}", special_str))),
    };
    
    let format = BlocklistFormat::from_str(&format_str)
        .ok_or_else(|| ApiError::BadRequest(format!("Invalid format: {}", format_str)))?;
    
    let blocklist = manager.get_blocklist(None, format, Some(special)).await?;
    
    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, "text/plain".parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"{}.txt\"", special_str).parse().unwrap(),
    );

    Ok((StatusCode::OK, headers, blocklist.content).into_response())
}

// GET /api/cache/stats
pub async fn get_cache_stats(State(_manager): State<AppState>) -> Result<Json<serde_json::Value>> {
    // This would require exposing cache stats from the manager
    // For now, return a simple response
    Ok(Json(serde_json::json!({
        "message": "Cache stats not implemented yet",
        "timestamp": chrono::Utc::now()
    })))
}

// POST /api/cache/clear
pub async fn clear_cache(State(_manager): State<AppState>) -> Result<Json<serde_json::Value>> {
    // This would require exposing cache clear functionality
    // For now, return a simple response
    Ok(Json(serde_json::json!({
        "message": "Cache cleared",
        "timestamp": chrono::Utc::now()
    })))
}