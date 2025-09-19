use crate::config::AppConfig;
use crate::error::{ApiError, Result};
use crate::models::BlocklistFormat;
use reqwest::Client;
use std::time::Duration;
use tracing::{info, warn, error};

pub struct BlocklistFetcher {
    client: Client,
    config: AppConfig,
}

impl BlocklistFetcher {
    pub fn new(config: AppConfig) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(config.hagezi.timeout))
            .user_agent("HaGeZi-API/1.0")
            .build()
            .expect("Failed to create HTTP client");
            
        Self { client, config }
    }
    
    pub async fn fetch(&self, format: &BlocklistFormat, filename: &str) -> Result<String> {
        let urls = self.config.get_blocklist_url(format.as_str(), filename);
        
        for (i, url) in urls.iter().enumerate() {
            info!("Attempting to fetch from URL {}: {}", i + 1, url);
            
            match self.fetch_from_url(url).await {
                Ok(content) => {
                    info!("Successfully fetched blocklist from {}", url);
                    return Ok(content);
                }
                Err(e) => {
                    warn!("Failed to fetch from {}: {}", url, e);
                    if i == urls.len() - 1 {
                        error!("All URLs failed, returning last error");
                        return Err(e);
                    }
                }
            }
        }
        
        Err(ApiError::NotFound(format!(
            "Could not fetch blocklist {} in format {}",
            filename, format.as_str()
        )))
    }
    
    async fn fetch_from_url(&self, url: &str) -> Result<String> {
        let response = self.client.get(url).send().await?;
        
        if !response.status().is_success() {
            return Err(ApiError::Internal(format!(
                "HTTP request failed with status: {}",
                response.status()
            )));
        }
        
        let content = response.text().await?;
        
        // Basic validation - check if it looks like a blocklist
        if content.trim().is_empty() {
            return Err(ApiError::InvalidFormat("Empty response".to_string()));
        }
        
        // Check for common blocklist indicators
        let has_header = content.contains("Title:") || content.contains("[Adblock");
        let has_domains = content.lines().any(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with('#') && !trimmed.starts_with('!')
        });
        
        if !has_header && !has_domains {
            return Err(ApiError::InvalidFormat(
                "Content does not appear to be a valid blocklist".to_string(),
            ));
        }
        
        Ok(content)
    }
    
    pub async fn test_connectivity(&self) -> Result<()> {
        let test_url = format!("{}/domains/light.txt", self.config.hagezi.base_url);
        
        info!("Testing connectivity to {}", test_url);
        
        let response = self.client.head(&test_url).send().await?;
        
        if response.status().is_success() {
            info!("Connectivity test successful");
            Ok(())
        } else {
            Err(ApiError::Internal(format!(
                "Connectivity test failed with status: {}",
                response.status()
            )))
        }
    }
}