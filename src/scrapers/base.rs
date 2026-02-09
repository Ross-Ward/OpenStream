use async_trait::async_trait;
use crate::core::{Event, ContentType, Result};

/// Base trait that all scrapers must implement
#[async_trait]
pub trait Scraper: Send + Sync {
    /// Scrape events from the source
    async fn scrape(&self) -> Result<Vec<Event>>;
    
    /// Get the name of this scraper
    fn name(&self) -> &str;
    
    /// Get the content type this scraper provides
    fn content_type(&self) -> ContentType;
    
    /// Get the source URL
    fn source_url(&self) -> &str;

    /// Scrape streams for a specific event URL (optional)
    async fn scrape_streams(&self, _url: &str) -> Result<Vec<crate::core::types::StreamLink>> {
        Ok(Vec::new())
    }
}
