use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Cache for query results
pub struct QueryCache {
    cache: HashMap<String, CacheEntry>,
    max_size: usize,
    default_ttl: Duration,
}

impl QueryCache {
    pub fn new(max_size: usize, default_ttl: Duration) -> Self {
        QueryCache {
            cache: HashMap::new(),
            max_size,
            default_ttl,
        }
    }

    pub fn get(&self, key: &str) -> Option<&Vec<u8>> {
        if let Some(entry) = self.cache.get(key) {
            if entry.is_expired() {
                return None;
            }
            return Some(&entry.data);
        }
        None
    }

    pub fn set(&mut self, key: String, data: Vec<u8>) {
        self.set_with_ttl(key, data, self.default_ttl);
    }

    pub fn set_with_ttl(&mut self, key: String, data: Vec<u8>, ttl: Duration) {
        if self.cache.len() >= self.max_size {
            self.evict_oldest();
        }

        let entry = CacheEntry {
            data,
            created_at: Instant::now(),
            ttl,
        };

        self.cache.insert(key, entry);
    }

    pub fn invalidate(&mut self, key: &str) {
        self.cache.remove(key);
    }

    pub fn clear(&mut self) {
        self.cache.clear();
    }

    fn evict_oldest(&mut self) {
        // Simple LRU eviction - remove first entry
        if let Some(key) = self.cache.keys().next().cloned() {
            self.cache.remove(&key);
        }
    }

    pub fn size(&self) -> usize {
        self.cache.len()
    }
}

impl Default for QueryCache {
    fn default() -> Self {
        Self::new(100, Duration::from_secs(300)) // 100 entries, 5 min TTL
    }
}

struct CacheEntry {
    data: Vec<u8>,
    created_at: Instant,
    ttl: Duration,
}

impl CacheEntry {
    fn is_expired(&self) -> bool {
        self.created_at.elapsed() > self.ttl
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_basic_operations() {
        let mut cache = QueryCache::new(10, Duration::from_secs(60));
        
        cache.set("key1".to_string(), vec![1, 2, 3]);
        assert_eq!(cache.get("key1"), Some(&vec![1, 2, 3]));
        
        cache.invalidate("key1");
        assert_eq!(cache.get("key1"), None);
    }

    #[test]
    fn test_cache_size_limit() {
        let mut cache = QueryCache::new(2, Duration::from_secs(60));
        
        cache.set("key1".to_string(), vec![1]);
        cache.set("key2".to_string(), vec![2]);
        cache.set("key3".to_string(), vec![3]); // Should evict oldest
        
        assert_eq!(cache.size(), 2);
    }
}
