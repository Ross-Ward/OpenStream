use async_trait::async_trait;
use headless_chrome::{Browser, LaunchOptions};
use scraper::{Html, Selector};
use chrono::{Utc, Duration, DateTime};
use crate::core::{
    types::{Event, ContentType, Category, StreamLink, StreamQuality},
    error::{StreamMaxError, Result},
};
use crate::scrapers::base::Scraper;

pub struct TotalSportekScraper {
    base_url: String,
}

impl TotalSportekScraper {
    pub fn new() -> Self {
        Self {
            base_url: std::env::var("TOTALSPORTEK_BASE_URL").expect("TOTALSPORTEK_BASE_URL must be set"),
        }
    }

    /// Classify sport based on category/title
    fn classify_sport(title: &str, category: &str) -> String {
        let text = format!("{} {}", title, category).to_lowercase();
        
        if text.contains("soccer") || text.contains("football") || text.contains("premier") || text.contains("liga") {
            "Soccer".to_string()
        } else if text.contains("nba") || text.contains("basketball") {
            "Basketball".to_string()
        } else if text.contains("nfl") || text.contains("american") {
            "American Football".to_string()
        } else if text.contains("formule") || text.contains("f1") || text.contains("racing") {
            "Motorsports".to_string()
        } else if text.contains("ufc") || text.contains("mma") || text.contains("boxing") {
            "MMA".to_string()
        } else if text.contains("tennis") {
            "Tennis".to_string()
        } else {
            "Other".to_string()
        }
    }

    /// Parse time string from TotalSportek
    fn parse_time(time_str: &str) -> DateTime<Utc> {
        let time_lower = time_str.to_lowercase();
        
        // If it says "live" or "started", it's happening now
        if time_lower.contains("live") || time_lower.contains("started") {
            return Utc::now();
        }
        
        // If it says "starting soon" or similar, assume 5 minutes
        if time_lower.contains("starting soon") || time_lower.contains("about to start") {
            return Utc::now() + Duration::minutes(5);
        }
        
        // Try to parse HH:MM format (e.g., "15:30", "3:45 PM")
        if let Some(parsed) = Self::parse_hhmm(&time_str) {
            return parsed;
        }
        
        // Try to parse relative time (e.g., "in 30 minutes", "in 2 hours")
        if time_lower.contains("in ") {
            if let Some(mins) = Self::extract_minutes(&time_lower) {
                return Utc::now() + Duration::minutes(mins);
            }
        }
        
        // Default: assume upcoming in 1 hour
        Utc::now() + Duration::hours(1)
    }
    
    /// Parse HH:MM time format
    fn parse_hhmm(time_str: &str) -> Option<DateTime<Utc>> {
        use chrono::{NaiveTime, Timelike};
        
        // Remove common suffixes
        let cleaned = time_str
            .replace("GMT", "")
            .replace("UTC", "")
            .replace("EST", "")
            .replace("PST", "")
            .trim()
            .to_string();
        
        // Try to parse as HH:MM
        if let Ok(time) = NaiveTime::parse_from_str(&cleaned, "%H:%M") {
            let now = Utc::now();
            let mut event_time = now
                .date_naive()
                .and_time(time)
                .and_utc();
            
            // If the time has already passed today, assume it's tomorrow
            if event_time < now {
                event_time = event_time + Duration::days(1);
            }
            
            return Some(event_time);
        }
        
        // Try 12-hour format with AM/PM
        if let Ok(time) = NaiveTime::parse_from_str(&cleaned, "%I:%M %p") {
            let now = Utc::now();
            let mut event_time = now
                .date_naive()
                .and_time(time)
                .and_utc();
            
            if event_time < now {
                event_time = event_time + Duration::days(1);
            }
            
            return Some(event_time);
        }
        
        None
    }
    
    /// Extract minutes from relative time string
    fn extract_minutes(text: &str) -> Option<i64> {
        // Look for patterns like "in 30 minutes" or "in 2 hours"
        if text.contains("minute") {
            // Extract number before "minute"
            let parts: Vec<&str> = text.split_whitespace().collect();
            for (i, part) in parts.iter().enumerate() {
                if part.contains("minute") && i > 0 {
                    if let Ok(mins) = parts[i - 1].parse::<i64>() {
                        return Some(mins);
                    }
                }
            }
        }
        
        if text.contains("hour") {
            let parts: Vec<&str> = text.split_whitespace().collect();
            for (i, part) in parts.iter().enumerate() {
                if part.contains("hour") && i > 0 {
                    if let Ok(hours) = parts[i - 1].parse::<i64>() {
                        return Some(hours * 60);
                    }
                }
            }
        }
        
        None
    }

    /// Scrape events from TotalSportek
    async fn scrape_events(&self) -> Result<Vec<Event>> {
        tracing::info!("[TotalSportek] Scraping events from {}", self.base_url);

        let browser = Browser::new(LaunchOptions {
            headless: true,
            ..Default::default()
        }).map_err(|e| StreamMaxError::Scraper(format!("Failed to launch browser: {}", e)))?;

        let tab = browser.new_tab()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to create tab: {}", e)))?;

        // Navigate to daily matches page
        tab.navigate_to(&format!("{}/matches", self.base_url))
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to navigate: {}", e)))?;

        tab.wait_for_element(".match-container")
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to wait for content: {}", e)))?;

        let html_content = tab.get_content()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to get content: {}", e)))?;

        let document = Html::parse_document(&html_content);
        let mut events = Vec::new(); // Use a Vec to collect events

        let item_selector = Selector::parse(".match-container").unwrap();
        let title_selector = Selector::parse(".match-title").unwrap();
        let time_selector = Selector::parse(".match-time").unwrap();
        let league_selector = Selector::parse(".league-name").unwrap();
        let link_selector = Selector::parse("a").unwrap();

        for element in document.select(&item_selector) {
            // Extract title (Teams)
            let title = element.select(&title_selector).next()
                .map(|e| e.text().collect::<String>().trim().to_string())
                .unwrap_or("Unknown Match".to_string());

            // Extract Time/Status
            let time_str = element.select(&time_selector).next()
                .map(|e| e.text().collect::<String>().trim().to_string())
                .unwrap_or("TBD".to_string());

            // Extract League
            let league = element.select(&league_selector).next()
                .map(|e| e.text().collect::<String>().trim().to_string())
                .unwrap_or("Unknown League".to_string());

            // Extract URL
            let url = element.select(&link_selector).next()
                .and_then(|a| a.value().attr("href"))
                .map(|u| if u.starts_with("http") { u.to_string() } else { format!("{}{}", self.base_url, u) })
                .unwrap_or_default();

            if url.is_empty() { continue; }

            // Parse teams
            let (home, away) = if title.contains(" vs ") {
                let parts: Vec<&str> = title.split(" vs ").collect();
                (
                    parts.get(0).unwrap_or(&"TBD").trim().to_string(),
                    parts.get(1).unwrap_or(&"TBD").trim().to_string()
                )
            } else {
                ("TBD".to_string(), "TBD".to_string())
            };

            // Parse time logic
            let commence_time = Self::parse_time(&time_str);

            let sport = Self::classify_sport(&title, &league);
            let id = format!("ts_{}_{}", 
                home.to_lowercase().replace(" ", ""), 
                away.to_lowercase().replace(" ", "")
            );

            events.push(Event {
                id,
                title: title.clone(),
                content_type: ContentType::Sports,
                commence_time,
                streams: Vec::new(), // Streams fetched on demand
                category: Some(Category {
                    id: format!("ts_{}", league.to_lowercase().replace(" ", "_")),
                    name: league,
                    sport: sport.clone(),
                    country: None,
                    logo: None,
                }),
                thumbnail: None,
                source: "TotalSportek".to_string(),
                url: Some(url),
                metadata: None,
                home_team: Some(home),
                away_team: Some(away),
                venue: None,
            });
        }

        tracing::info!("[TotalSportek] Found {} events", events.len());
        Ok(events)
    }

    /// On-demand stream fetching
    pub async fn scrape_streams(&self, url: &str) -> Result<Vec<StreamLink>> {
        tracing::info!("[TotalSportek] Scraping streams from {}", url);

        let browser = Browser::new(LaunchOptions {
            headless: true,
            ..Default::default()
        }).map_err(|e| StreamMaxError::Scraper(format!("Failed to launch browser: {}", e)))?;

        let tab = browser.new_tab()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to create tab: {}", e)))?;

        tab.navigate_to(url)
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to navigate: {}", e)))?;

        // Wait for table of links
        match tab.wait_for_element("table.links-table") {
            Ok(_) => {},
            Err(_) => return Ok(Vec::new()), // No links found
        }

        let html_content = tab.get_content()
             .map_err(|e| StreamMaxError::Scraper(format!("Failed to get content: {}", e)))?;

        let document = Html::parse_document(&html_content);
        let mut streams = Vec::new();

        let row_selector = Selector::parse("table.links-table tr").unwrap();
        let link_selector = Selector::parse("a").unwrap();

        for row in document.select(&row_selector) {
            if let Some(link_el) = row.select(&link_selector).next() {
                let stream_url = link_el.value().attr("href").unwrap_or("").to_string();
                let name = link_el.text().collect::<String>().trim().to_string();

                if !stream_url.is_empty() {
                    streams.push(StreamLink {
                        streamer: "TotalSportek".to_string(),
                        link_name: name,
                        url: stream_url,
                        quality: StreamQuality::HD,
                        language: "English".to_string(),
                        ads: 1, // Assume ads
                        mobile_supported: true,
                        note: None,
                        referer: None,
                        headers: None,
                    });
                }
            }
        }

        Ok(streams)
    }
}

#[async_trait]
impl Scraper for TotalSportekScraper {
    fn name(&self) -> &str {
        "TotalSportek"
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
    
    // Note: Scraper trait needs update to include scrape_streams default impl or override
}
