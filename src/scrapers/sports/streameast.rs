use async_trait::async_trait;
use headless_chrome::{Browser, LaunchOptions};
use scraper::{Html, Selector};
use chrono::{Utc, Duration};
use crate::core::{
    types::{Event, ContentType, Category},
    error::{StreamMaxError, Result},
};
use crate::scrapers::base::Scraper;

const BASE_URL: &str = "https://streameast.app";
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

pub struct StreamEastScraper {
    base_url: String,
}

impl StreamEastScraper {
    pub fn new() -> Self {
        Self {
            base_url: BASE_URL.to_string(),
        }
    }

    /// Classify sport based on category name
    fn classify_sport(category: &str) -> String {
        let cat = category.to_lowercase();
        if cat.contains("soccer") || cat.contains("football") || cat.contains("ucl") || cat.contains("premier") {
            "Soccer".to_string()
        } else if cat.contains("nba") || cat.contains("basketball") {
            "Basketball".to_string()
        } else if cat.contains("nfl") || cat.contains("american") {
            "American Football".to_string()
        } else if cat.contains("nhl") || cat.contains("hockey") {
            "Hockey".to_string()
        } else if cat.contains("ufc") || cat.contains("mma") || cat.contains("boxing") {
            "MMA".to_string()
        } else if cat.contains("tennis") {
            "Tennis".to_string()
        } else if cat.contains("f1") || cat.contains("formula") || cat.contains("racing") {
            "Motorsports".to_string()
        } else if cat.contains("mlb") || cat.contains("baseball") {
            "Baseball".to_string()
        } else {
            "Other".to_string()
        }
    }

    /// Scrape events from StreamEast
    async fn scrape_events(&self) -> Result<Vec<Event>> {
        tracing::info!("[StreamEast] Scraping events from {}", self.base_url);

        // Launch browser (we can optimize by reusing the browser instance if needed)
        let browser = Browser::new(LaunchOptions {
            headless: true,
            ..Default::default()
        }).map_err(|e| StreamMaxError::Scraper(format!("Failed to launch browser: {}", e)))?;

        let tab = browser.new_tab()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to create tab: {}", e)))?;

        // Navigate to page
        tab.navigate_to(&self.base_url)
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to navigate: {}", e)))?;

        // Wait for content
        tab.wait_for_element(".match-list")
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to wait for content: {}", e)))?;

        // Get content
        let html_content = tab.get_content()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to get content: {}", e)))?;

        let document = Html::parse_document(&html_content);
        let mut events = Vec::new();

        // StreamEast structure: .match-list -> .match-item
        let match_selector = Selector::parse(".match-item, a.match-link").unwrap();
        
        for element in document.select(&match_selector) {
            // Extract basic info
            let url = element.value().attr("href").unwrap_or("").to_string();
            if url.is_empty() { continue; }
            
            let full_url = if url.starts_with("http") { url } else { format!("{}{}", self.base_url, url) };
            
            // Extract text content for parsing
            let text = element.text().collect::<Vec<_>>().join(" ");
            
            // Try to parse teams (usually separated by "vs" or similar)
            let (home_team, away_team, title) = if text.contains(" vs ") {
                let parts: Vec<&str> = text.split(" vs ").collect();
                if parts.len() >= 2 {
                    (parts[0].trim().to_string(), parts[1].trim().to_string(), text.trim().to_string())
                } else {
                    ("TBD".to_string(), "TBD".to_string(), text.trim().to_string())
                }
            } else {
                ("TBD".to_string(), "TBD".to_string(), text.trim().to_string())
            };
            
            // Assume upcoming if we can't parse time yet
            let commence_time = Utc::now() + Duration::hours(1); 
            
            // Basic categorization
            let sport = "Various".to_string(); // Need better extraction logic for sport
            let event_id = format!("se_{}", title.to_lowercase().replace(" ", "_").replace(|c: char| !c.is_alphanumeric(), ""));

            let event = Event {
                id: event_id,
                title,
                content_type: ContentType::Sports,
                commence_time,
                streams: Vec::new(),
                category: Some(Category {
                    id: "streameast_general".to_string(),
                    name: "StreamEast Events".to_string(),
                    sport,
                    country: None,
                    logo: None,
                }),
                thumbnail: None,
                source: "StreamEast".to_string(),
                url: Some(full_url),
                metadata: None,
                home_team: Some(home_team),
                away_team: Some(away_team),
                venue: None,
            };

            events.push(event);
        }

        tracing::info!("[StreamEast] Found {} events", events.len());
        Ok(events)
    }
}

#[async_trait]
impl Scraper for StreamEastScraper {
    fn name(&self) -> &str {
        "StreamEast"
    }

    fn content_type(&self) -> ContentType {
        ContentType::Sports
    }

    fn source_url(&self) -> &str {
        &self.base_url
    }

    async fn scrape(&self) -> Result<Vec<Event>> {
        self.scrape_events().await
    }
}
