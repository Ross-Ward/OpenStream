use async_trait::async_trait;
use headless_chrome::{Browser, LaunchOptions};
use scraper::{Html, Selector};
use chrono::{DateTime, Utc, Duration};

use crate::core::{
    types::{Event, StreamLink, ContentType, Category, StreamQuality},
    error::{StreamMaxError, Result},
};
use crate::scrapers::base::Scraper;

const BASE_URL: &str = "https://sportsurge100.is";
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

pub struct SportSurgeScraper {
    base_url: String,
}

impl SportSurgeScraper {
    pub fn new() -> Self {
        Self {
            base_url: BASE_URL.to_string(),
        }
    }

    /// Classify sport based on league name and icon
    fn classify_sport(league: &str, icon: &str) -> String {
        let league_lower = league.to_lowercase();
        let icon_lower = icon.to_lowercase();

        if league_lower.contains("nba") || icon_lower.contains("basketball") {
            "Basketball".to_string()
        } else if league_lower.contains("nfl") || icon_lower.contains("football") {
            "American Football".to_string()
        } else if league_lower.contains("hockey") || league_lower.contains("nhl") || icon_lower.contains("hockey") {
            "NHL".to_string()
        } else if league_lower.contains("soccer") || league_lower.contains("football") || icon_lower.contains("soccer")
            || league_lower.contains("league") || league_lower.contains("liga") || league_lower.contains("serie a")
            || league_lower.contains("bundesliga") || league_lower.contains("cup") {
            "Soccer".to_string()
        } else if league_lower.contains("ufc") || league_lower.contains("mma") || icon_lower.contains("ufc") || league_lower.contains("wwe") {
            "MMA".to_string()
        } else if league_lower.contains("boxing") || icon_lower.contains("boxing") {
            "Boxing".to_string()
        } else if league_lower.contains("tennis") || icon_lower.contains("tennis") {
            "Tennis".to_string()
        } else if league_lower.contains("f1") || league_lower.contains("grand prix") {
            "Formula 1".to_string()
        } else {
            "Other".to_string()
        }
    }
    
    /// Parse event time from time status string
    fn parse_event_time(time_str: &str) -> DateTime<Utc> {
        let time_lower = time_str.to_lowercase();
        
        // If it says "live", it's happening now
        if time_lower.contains("live") {
            return Utc::now();
        }
        
        // If it says "finished" or "ft", it ended 3 hours ago
        if time_lower.contains("finished") || time_lower.contains("ft") {
            return Utc::now() - Duration::hours(3);
        }
        
        // Try to parse time like "3:00 PM" or "15:00"
        // For now, if we can't parse it, assume it's upcoming soon
        // TODO: Implement proper time parsing with chrono
        
        // Default to 1 hour from now for upcoming events
        Utc::now() + Duration::hours(1)
    }

    /// Scrape events from SportSurge homepage
    async fn scrape_events(&self) -> Result<Vec<Event>> {
        tracing::info!("[SportSurge] Scraping events from {}", self.base_url);

        // Launch browser
        let browser = Browser::new(LaunchOptions {
            headless: true,
            ..Default::default()
        }).map_err(|e| StreamMaxError::Scraper(format!("Failed to launch browser: {}", e)))?;

        let tab = browser.new_tab()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to create tab: {}", e)))?;

        // Navigate to page
        tab.navigate_to(&self.base_url)
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to navigate: {}", e)))?;

        // Wait for page to load
        tab.wait_for_element(".div-main-box")
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to wait for content: {}", e)))?;

        // Get page HTML
        let html_content = tab.get_content()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to get content: {}", e)))?;

        // Parse HTML
        let document = Html::parse_document(&html_content);
        let mut events = Vec::new();

        // Select league headers
        let league_selector = Selector::parse(".div-main-box .my-1")
            .map_err(|e| StreamMaxError::Parse(format!("Invalid selector: {}", e)))?;
        
        let team_selector = Selector::parse(".txt-team")
            .map_err(|e| StreamMaxError::Parse(format!("Invalid selector: {}", e)))?;
        
        let time_selector = Selector::parse(".time-txt span.text-dark-l span")
            .map_err(|e| StreamMaxError::Parse(format!("Invalid selector: {}", e)))?;

        let img_selector = Selector::parse("img")
            .map_err(|e| StreamMaxError::Parse(format!("Invalid selector: {}", e)))?;

        let span_selector = Selector::parse("span")
            .map_err(|e| StreamMaxError::Parse(format!("Invalid selector: {}", e)))?;

        // Iterate through league sections
        for league_header in document.select(&league_selector) {
            // Get league name
            let league_name = league_header
                .select(&span_selector)
                .next()
                .map(|e| e.text().collect::<String>().trim().to_string())
                .unwrap_or_else(|| "Unknown".to_string());

            // Get league icon
            let league_icon = league_header
                .select(&img_selector)
                .next()
                .and_then(|img| img.value().attr("src"))
                .unwrap_or("")
                .to_string();

            // Get sport classification
            let sport = Self::classify_sport(&league_name, &league_icon);

            // Find event cards (next siblings until next league header)
            let mut current = league_header.next_sibling();
            
            while let Some(node) = current {
                if let Some(element) = node.value().as_element() {
                    // Check if we've hit the next league header
                    if element.attr("class").map_or(false, |c| c.contains("my-1")) {
                        break;
                    }

                    // Check if this is an event link
                    if element.name() == "a" {
                        let event_element = scraper::ElementRef::wrap(node).unwrap();
                        
                        // Extract teams
                        let teams: Vec<String> = event_element
                            .select(&team_selector)
                            .map(|e| e.text().collect::<String>().trim().to_string())
                            .collect();

                        if teams.len() >= 2 {
                            let home_team = teams[0].clone();
                            let away_team = teams[1].clone();

                            // Extract time/status
                            let time_status = event_element
                                .select(&time_selector)
                                .next()
                                .map(|e| e.text().collect::<String>().trim().to_string())
                                .unwrap_or_else(|| "TBD".to_string());

                            // Extract URL
                            let url = element.attr("href")
                                .unwrap_or("")
                                .to_string();

                            // Create event ID
                            let event_id = format!(
                                "ss_{}_{}",
                                home_team.to_lowercase().replace(" ", ""),
                                away_team.to_lowercase().replace(" ", "")
                            );

                            // Create metadata HashMap
                            let mut metadata = std::collections::HashMap::new();
                            metadata.insert("time_status".to_string(), time_status.clone());
                            metadata.insert("sport".to_string(), sport.clone());
                            metadata.insert("league_icon".to_string(), league_icon.clone());

                            // Parse event time
                            let commence_time = Self::parse_event_time(&time_status);

                            // Create event
                            let event = Event {
                                id: event_id,
                                title: format!("{} vs {}", home_team, away_team),
                                content_type: ContentType::Sports,
                                commence_time,
                                streams: Vec::new(),
                                category: Some(Category {
                                    id: format!("sportsurge_{}", league_name.to_lowercase().replace(" ", "_")),
                                    name: league_name.clone(),
                                    sport: sport.clone(),
                                    country: Some("Various".to_string()),
                                    logo: Some(league_icon.clone()),
                                }),
                                thumbnail: Some(league_icon.clone()),
                                source: "SportSurge".to_string(),
                                url: Some(url),
                                metadata: Some(metadata),
                                home_team: Some(home_team),
                                away_team: Some(away_team),
                                venue: None,
                            };

                            events.push(event);
                        }
                    }
                }
                
                current = node.next_sibling();
            }
        }

        tracing::info!("[SportSurge] Found {} events", events.len());
        Ok(events)
    }

    /// Scrape stream links from an event page
    pub async fn scrape_streams(&self, url: &str) -> Result<Vec<StreamLink>> {
        tracing::info!("[SportSurge] Scraping streams from {}", url);

        // Launch browser
        let browser = Browser::new(LaunchOptions {
            headless: true,
            ..Default::default()
        }).map_err(|e| StreamMaxError::Scraper(format!("Failed to launch browser: {}", e)))?;

        let tab = browser.new_tab()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to create tab: {}", e)))?;

        // Navigate to event page
        tab.navigate_to(url)
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to navigate: {}", e)))?;

        // Wait for stream table
        tab.wait_for_element("tr#tr-round")
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to wait for streams: {}", e)))?;

        // Get page HTML
        let html_content = tab.get_content()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to get content: {}", e)))?;

        // Parse HTML
        let document = Html::parse_document(&html_content);
        let mut streams = Vec::new();

        // Select stream rows
        let row_selector = Selector::parse("tr#tr-round")
            .map_err(|e| StreamMaxError::Parse(format!("Invalid selector: {}", e)))?;
        
        let input_selector = Selector::parse("input[type=\"hidden\"]")
            .map_err(|e| StreamMaxError::Parse(format!("Invalid selector: {}", e)))?;
        
        let td_selector = Selector::parse("td")
            .map_err(|e| StreamMaxError::Parse(format!("Invalid selector: {}", e)))?;

        for row in document.select(&row_selector) {
            // Get stream URL from hidden input
            let stream_url = row
                .select(&input_selector)
                .next()
                .and_then(|input| input.value().attr("value"))
                .unwrap_or("")
                .to_string();

            if stream_url.is_empty() {
                continue;
            }

            // Get table cells
            let cells: Vec<_> = row.select(&td_selector).collect();
            
            if cells.len() < 7 {
                continue;
            }

            // Extract metadata
            let name = cells[1].text().collect::<String>().trim().to_string();
            let reputation = cells[2].text().collect::<String>().trim().to_string();
            let quality = cells[3].text().collect::<String>().trim().to_string();
            let language = cells[4].text().collect::<String>().trim().to_string();
            let ads_text = cells[5].text().collect::<String>().trim().to_string();
            let channel = cells[6].text().collect::<String>().trim().to_string();

            // Parse quality
            let stream_quality = match quality.to_uppercase().as_str() {
                "FULL HD" | "1080P" | "FHD" => StreamQuality::FullHD,
                "4K" | "UHD" => StreamQuality::UHD4K,
                "HD" | "720P" => StreamQuality::HD,
                _ => StreamQuality::SD,
            };

            // Parse ad count
            let ads = ads_text.parse::<u8>().unwrap_or(0);

            // Create stream link
            let stream = StreamLink {
                streamer: name.clone(),
                link_name: if channel.is_empty() { name } else { channel },
                url: stream_url,
                quality: stream_quality,
                language: if language.is_empty() { "English".to_string() } else { language },
                ads,
                mobile_supported: true,
                note: Some(format!("Reputation: {}", reputation)),
                referer: None,
                headers: None,
            };

            streams.push(stream);
        }

        tracing::info!("[SportSurge] Found {} streams", streams.len());
        Ok(streams)
    }
}

#[async_trait]
impl Scraper for SportSurgeScraper {
    async fn scrape(&self) -> Result<Vec<Event>> {
        self.scrape_events().await
    }

    fn name(&self) -> &str {
        "SportSurge"
    }

    fn content_type(&self) -> ContentType {
        ContentType::Sports
    }

    fn source_url(&self) -> &str {
        &self.base_url
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sport_classification() {
        assert_eq!(SportSurgeScraper::classify_sport("NBA", ""), "Basketball");
        assert_eq!(SportSurgeScraper::classify_sport("NFL", ""), "American Football");
        assert_eq!(SportSurgeScraper::classify_sport("Premier League", ""), "Soccer");
        assert_eq!(SportSurgeScraper::classify_sport("UFC 300", ""), "MMA");
        assert_eq!(SportSurgeScraper::classify_sport("Formula 1", ""), "Formula 1");
    }
}
