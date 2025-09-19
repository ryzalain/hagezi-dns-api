use crate::models::BlocklistResponse;
use std::collections::HashMap;
use std::time::{Duration, Instant};

pub struct CacheEntry {
    pub data: BlocklistResponse,
    pub inserted_at: Instant,
    pub ttl: Duration,
}

impl CacheEntry {
    pub fn new(data: BlocklistResponse, ttl: u64) -> Self {
        Self {
            data,
            inserted_at: Instant::now(),
            ttl: Duration::from_secs(ttl),
        }
    }
    
    pub fn is_expired(&self) -> bool {
        self.inserted_at.elapsed() > self.ttl
    }
}

pub struct BlocklistCache {
    cache: HashMap<String, CacheEntry>,
    max_size: usize,
    default_ttl: u64,
}

impl BlocklistCache {
    pub fn new(max_size: usize, default_ttl: u64) -> Self {
        Self {
            cache: HashMap::new(),
            max_size,
            default_ttl,
        }
    }
    
    pub fn get(&self, key: &str) -> Option<&BlocklistResponse> {
        if let Some(entry) = self.cache.get(key) {
            if !entry.is_expired() {
                return Some(&entry.data);
            }
        }
        None
    }
    
    pub fn insert(&mut self, key: String, data: BlocklistResponse) {
        // Clean up expired entries first
        self.cleanup_expired();
        
        // If we're at capacity, remove the oldest entry
        if self.cache.len() >= self.max_size {
            self.evict_oldest();
        }
        
        let entry = CacheEntry::new(data, self.default_ttl);
        self.cache.insert(key, entry);
    }
    
    pub fn remove(&mut self, key: &str) -> Option<BlocklistResponse> {
        self.cache.remove(key).map(|entry| entry.data)
    }
    
    pub fn clear(&mut self) {
        self.cache.clear();
    }
    
    pub fn size(&self) -> usize {
        self.cache.len()
    }
    
    pub fn cleanup_expired(&mut self) {
        let expired_keys: Vec<String> = self.cache
            .iter()
            .filter(|(_, entry)| entry.is_expired())
            .map(|(key, _)| key.clone())
            .collect();
            
        for key in expired_keys {
            self.cache.remove(&key);
        }
    }
    
    fn evict_oldest(&mut self) {
        if let Some(oldest_key) = self.cache
            .iter()
            .min_by_key(|(_, entry)| entry.inserted_at)
            .map(|(key, _)| key.clone())
        {
            self.cache.remove(&oldest_key);
        }
    }
    
    pub fn get_stats(&self) -> CacheStats {
        let _now = Instant::now();
        let mut expired_count = 0;
        let mut total_size = 0;
        
        for entry in self.cache.values() {
            if entry.is_expired() {
                expired_count += 1;
            }
            total_size += entry.data.content.len();
        }
        
        CacheStats {
            total_entries: self.cache.len(),
            expired_entries: expired_count,
            active_entries: self.cache.len() - expired_count,
            total_size_bytes: total_size,
            max_size: self.max_size,
        }
    }
}

#[derive(Debug)]
pub struct CacheStats {
    pub total_entries: usize,
    pub expired_entries: usize,
    pub active_entries: usize,
    pub total_size_bytes: usize,
    pub max_size: usize,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::*;
    use chrono::Utc;
    
    fn create_test_response() -> BlocklistResponse {
        BlocklistResponse {
            info: BlocklistInfo {
                title: "Test".to_string(),
                description: "Test".to_string(),
                homepage: "Test".to_string(),
                license: "Test".to_string(),
                issues: "Test".to_string(),
                expires: "Test".to_string(),
                last_modified: Utc::now(),
                version: "Test".to_string(),
                syntax: "Test".to_string(),
                entries: 0,
            },
            content: "test content".to_string(),
            format: BlocklistFormat::Domains,
            level: Some(BlocklistLevel::Pro),
            special: None,
        }
    }
    
    #[test]
    fn test_cache_insert_and_get() {
        let mut cache = BlocklistCache::new(10, 3600);
        let response = create_test_response();
        
        cache.insert("test_key".to_string(), response);
        
        let retrieved = cache.get("test_key");
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().content, "test content");
    }
    
    #[test]
    fn test_cache_expiry() {
        let mut cache = BlocklistCache::new(10, 0); // 0 second TTL
        let response = create_test_response();
        
        cache.insert("test_key".to_string(), response);
        
        // Should be expired immediately
        std::thread::sleep(std::time::Duration::from_millis(1));
        let retrieved = cache.get("test_key");
        assert!(retrieved.is_none());
    }
    
    #[test]
    fn test_cache_eviction() {
        let mut cache = BlocklistCache::new(2, 3600); // Max 2 entries
        
        cache.insert("key1".to_string(), create_test_response());
        cache.insert("key2".to_string(), create_test_response());
        cache.insert("key3".to_string(), create_test_response()); // Should evict key1
        
        assert!(cache.get("key1").is_none());
        assert!(cache.get("key2").is_some());
        assert!(cache.get("key3").is_some());
        assert_eq!(cache.size(), 2);
    }
}