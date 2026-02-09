use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use chrono::{DateTime, Utc, Duration};

/// Simple in-memory cache with TTL
pub struct Cache<T: Clone> {
    store: Arc<RwLock<HashMap<String, CacheEntry<T>>>>,
    default_ttl: Duration,
}

struct CacheEntry<T> {
    data: T,
    expires_at: DateTime<Utc>,
}

impl<T: Clone> Cache<T> {
    pub fn new(ttl_seconds: i64) -> Self {
        Self {
            store: Arc::new(RwLock::new(HashMap::new())),
            default_ttl: Duration::seconds(ttl_seconds),
        }
    }

    pub async fn get(&self, key: &str) -> Option<T> {
        let store = self.store.read().await;
        
        if let Some(entry) = store.get(key) {
            if Utc::now() < entry.expires_at {
                return Some(entry.data.clone());
            }
        }
        
        None
    }

    pub async fn set(&self, key: String, value: T) {
        self.set_with_ttl(key, value, self.default_ttl).await;
    }

    pub async fn set_with_ttl(&self, key: String, value: T, ttl: Duration) {
        let mut store = self.store.write().await;
        store.insert(key, CacheEntry {
            data: value,
            expires_at: Utc::now() + ttl,
        });
    }

    pub async fn invalidate(&self, key: &str) {
        let mut store = self.store.write().await;
        store.remove(key);
    }

    pub async fn clear(&self) {
        let mut store = self.store.write().await;
        store.clear();
    }

    /// Remove expired entries
    pub async fn cleanup(&self) {
        let mut store = self.store.write().await;
        let now = Utc::now();
        store.retain(|_, entry| entry.expires_at > now);
    }
}

impl<T: Clone> Clone for Cache<T> {
    fn clone(&self) -> Self {
        Self {
            store: Arc::clone(&self.store),
            default_ttl: self.default_ttl,
        }
    }
}
