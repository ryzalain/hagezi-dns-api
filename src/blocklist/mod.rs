pub mod fetcher;
pub mod parser;
pub mod compiler;
pub mod cache;

use crate::error::Result;
use crate::models::*;
use crate::config::AppConfig;
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::RwLock;

pub struct BlocklistManager {
    config: AppConfig,
    cache: Arc<RwLock<cache::BlocklistCache>>,
    pub fetcher: fetcher::BlocklistFetcher,
}

impl BlocklistManager {
    pub fn new(config: AppConfig) -> Self {
        let cache = Arc::new(RwLock::new(cache::BlocklistCache::new(
            config.cache.max_size,
            config.cache.ttl,
        )));
        
        let fetcher = fetcher::BlocklistFetcher::new(config.clone());
        
        Self {
            config,
            cache,
            fetcher,
        }
    }
    
    pub async fn get_blocklist(
        &self,
        level: Option<BlocklistLevel>,
        format: BlocklistFormat,
        special: Option<SpecialList>,
    ) -> Result<BlocklistResponse> {
        let cache_key = self.generate_cache_key(&level, &format, &special);
        
        // Check cache first
        if self.config.cache.enabled {
            let cache = self.cache.read().await;
            if let Some(cached) = cache.get(&cache_key) {
                return Ok(cached.clone());
            }
        }
        
        // Fetch from source
        let response = self.fetch_blocklist(level, format, special).await?;
        
        // Cache the response
        if self.config.cache.enabled {
            let mut cache = self.cache.write().await;
            cache.insert(cache_key, response.clone());
        }
        
        Ok(response)
    }
    
    pub async fn compile_blocklists(&self, request: CompileRequest) -> Result<CompileResponse> {
        let start_time = std::time::Instant::now();
        let mut all_domains = HashSet::new();
        let mut total_entries = 0;
        
        for list_request in request.lists {
            let blocklist = self.get_blocklist(
                list_request.level,
                list_request.format.clone(),
                list_request.special,
            ).await?;
            
            let domains = parser::parse_blocklist(&blocklist.content, &list_request.format)?;
            total_entries += domains.len();
            
            // Add custom domains if provided
            if let Some(custom) = &list_request.custom_domains {
                for domain in custom {
                    all_domains.insert(domain.clone());
                }
            }
            
            // Add domains, excluding any specified exclusions
            for domain in domains {
                if let Some(exclude) = &list_request.exclude_domains {
                    if !exclude.contains(&domain) {
                        all_domains.insert(domain);
                    }
                } else {
                    all_domains.insert(domain);
                }
            }
        }
        
        let unique_entries = all_domains.len();
        let content = compiler::compile_to_format(&all_domains, &request.output_format)?;
        let compilation_time = start_time.elapsed().as_secs_f64();
        
        Ok(CompileResponse {
            content,
            format: request.output_format,
            total_entries: total_entries as u32,
            unique_entries: unique_entries as u32,
            compilation_time,
        })
    }
    
    async fn fetch_blocklist(
        &self,
        level: Option<BlocklistLevel>,
        format: BlocklistFormat,
        special: Option<SpecialList>,
    ) -> Result<BlocklistResponse> {
        let filename = self.generate_filename(&level, &special);
        let content = self.fetcher.fetch(&format, &filename).await?;
        let info = parser::parse_header(&content)?;
        
        Ok(BlocklistResponse {
            info,
            content,
            format,
            level,
            special,
        })
    }
    
    fn generate_filename(&self, level: &Option<BlocklistLevel>, special: &Option<SpecialList>) -> String {
        match (level, special) {
            (Some(level), None) => format!("{}.txt", level.as_str()),
            (None, Some(special)) => format!("{}.txt", special.as_str()),
            (Some(level), Some(special)) => format!("{}.{}.txt", special.as_str(), level.as_str()),
            (None, None) => "pro.txt".to_string(), // default
        }
    }
    
    fn generate_cache_key(
        &self,
        level: &Option<BlocklistLevel>,
        format: &BlocklistFormat,
        special: &Option<SpecialList>,
    ) -> String {
        format!(
            "{}:{}:{}",
            level.as_ref().map(|l| l.as_str()).unwrap_or("none"),
            format.as_str(),
            special.as_ref().map(|s| s.as_str()).unwrap_or("none")
        )
    }
}