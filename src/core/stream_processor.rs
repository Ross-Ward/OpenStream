use crate::core::{
    error::{StreamMaxError, Result},
    types::{StreamInfo, StreamType, StreamVariant},
};
use headless_chrome::{Browser, LaunchOptions};
use scraper::{Html, Selector};
use std::time::Duration as StdDuration;

/// Stream processor for extracting and sanitizing stream URLs
pub struct StreamProcessor {
    browser: Option<Browser>,
}

impl StreamProcessor {
    pub fn new() -> Self {
        Self { browser: None }
    }

    /// Initialize browser for processing
    fn get_browser(&mut self) -> Result<&Browser> {
        if self.browser.is_none() {
            let browser = Browser::new(LaunchOptions {
                headless: true,
                ..Default::default()
            })
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to launch browser: {}", e)))?;
            self.browser = Some(browser);
        }
        Ok(self.browser.as_ref().unwrap())
    }

    /// Extract stream information from a URL
    pub async fn extract_stream_url(&mut self, url: &str) -> Result<StreamInfo> {
        tracing::info!("[StreamProcessor] Extracting stream from: {}", url);

        let stream_type = StreamType::from_url(url);

        match stream_type {
            StreamType::HLS | StreamType::MP4 | StreamType::WEBM => {
                // Direct video URL, no extraction needed
                Ok(StreamInfo {
                    video_url: url.to_string(),
                    stream_type,
                    variants: vec![StreamVariant {
                        quality: "Auto".to_string(),
                        url: url.to_string(),
                        bandwidth: None,
                    }],
                    requires_proxy: false,
                    referer: None,
                })
            }
            StreamType::Embed | StreamType::Unknown => {
                // Need to extract from embed page
                self.extract_from_embed(url).await
            }
        }
    }

    /// Extract video URL from embed page
    async fn extract_from_embed(&mut self, embed_url: &str) -> Result<StreamInfo> {
        let browser = self.get_browser()?;
        let tab = browser
            .new_tab()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to create tab: {}", e)))?;

        // Navigate to embed page
        tab.navigate_to(embed_url)
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to navigate: {}", e)))?;

        // Wait a bit for page to load
        std::thread::sleep(StdDuration::from_secs(3));

        let html_content = tab
            .get_content()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to get content: {}", e)))?;

        // Try to find video URLs in the page
        if let Some(video_url) = self.find_video_url(&html_content) {
            let stream_type = StreamType::from_url(&video_url);
            
            // If it's an m3u8, try to parse variants
            let variants = if stream_type == StreamType::HLS {
                self.parse_m3u8_variants(&video_url).await.unwrap_or_else(|_| {
                    vec![StreamVariant {
                        quality: "Auto".to_string(),
                        url: video_url.clone(),
                        bandwidth: None,
                    }]
                })
            } else {
                vec![StreamVariant {
                    quality: "Auto".to_string(),
                    url: video_url.clone(),
                    bandwidth: None,
                }]
            };

            Ok(StreamInfo {
                video_url: video_url.clone(),
                stream_type,
                variants,
                requires_proxy: true,
                referer: Some(embed_url.to_string()),
            })
        } else {
            Err(StreamMaxError::Scraper(
                "Could not extract video URL from embed page".to_string(),
            ))
        }
    }

    /// Find video URL in HTML content
    fn find_video_url(&self, html: &str) -> Option<String> {
        let document = Html::parse_document(html);

        // Try to find video source tags
        if let Ok(video_selector) = Selector::parse("video source, video") {
            for element in document.select(&video_selector) {
                if let Some(src) = element.value().attr("src") {
                    if src.contains(".m3u8") || src.contains(".mp4") {
                        return Some(src.to_string());
                    }
                }
            }
        }

        // Try to find iframe sources
        if let Ok(iframe_selector) = Selector::parse("iframe") {
            for element in document.select(&iframe_selector) {
                if let Some(src) = element.value().attr("src") {
                    if src.contains(".m3u8") || src.contains(".mp4") {
                        return Some(src.to_string());
                    }
                }
            }
        }

        // Try to find in script tags (common pattern)
        if let Ok(script_selector) = Selector::parse("script") {
            for element in document.select(&script_selector) {
                let text = element.text().collect::<String>();
                
                // Look for m3u8 URLs
                if let Some(m3u8_url) = self.extract_url_from_text(&text, ".m3u8") {
                    return Some(m3u8_url);
                }
                
                // Look for mp4 URLs
                if let Some(mp4_url) = self.extract_url_from_text(&text, ".mp4") {
                    return Some(mp4_url);
                }
            }
        }

        None
    }

    /// Extract URL from text containing a specific extension
    fn extract_url_from_text(&self, text: &str, extension: &str) -> Option<String> {
        // Find all occurrences of the extension
        for (idx, _) in text.match_indices(extension) {
            // Look backwards to find the start of the URL
            let before = &text[..idx];
            let start_idx = before.rfind(|c: char| c == '"' || c == '\'' || c == '(' || c == ' ')
                .map(|i| i + 1)
                .unwrap_or(0);
            
            // Look forwards to find the end
            let after_start = idx + extension.len();
            let end_idx = text[after_start..]
                .find(|c: char| c == '"' || c == '\'' || c == ')' || c == ' ')
                .map(|i| after_start + i)
                .unwrap_or(text.len());
            
            let url = &text[start_idx..end_idx];
            
            // Validate it looks like a URL
            if url.starts_with("http") || url.starts_with("//") {
                return Some(url.to_string());
            }
        }
        
        None
    }

    /// Parse m3u8 playlist to find variants
    async fn parse_m3u8_variants(&self, m3u8_url: &str) -> Result<Vec<StreamVariant>> {
        // Fetch the m3u8 content
        let response = reqwest::get(m3u8_url)
            .await
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to fetch m3u8: {}", e)))?;
        
        let content = response
            .text()
            .await
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to read m3u8: {}", e)))?;

        let mut variants = Vec::new();
        let lines: Vec<&str> = content.lines().collect();

        for i in 0..lines.len() {
            let line = lines[i];
            
            // Look for variant streams
            if line.starts_with("#EXT-X-STREAM-INF:") {
                // Parse bandwidth and resolution
                let bandwidth = self.extract_bandwidth(line);
                let quality = self.extract_resolution(line)
                    .unwrap_or_else(|| format!("{}kbps", bandwidth.unwrap_or(0) / 1000));
                
                // Next line should be the URL
                if i + 1 < lines.len() {
                    let variant_url = lines[i + 1];
                    let full_url = self.resolve_url(m3u8_url, variant_url);
                    
                    variants.push(StreamVariant {
                        quality,
                        url: full_url,
                        bandwidth,
                    });
                }
            }
        }

        // If no variants found, return the master playlist
        if variants.is_empty() {
            variants.push(StreamVariant {
                quality: "Auto".to_string(),
                url: m3u8_url.to_string(),
                bandwidth: None,
            });
        }

        Ok(variants)
    }

    /// Extract bandwidth from m3u8 line
    fn extract_bandwidth(&self, line: &str) -> Option<u32> {
        if let Some(start) = line.find("BANDWIDTH=") {
            let after = &line[start + 10..];
            let end = after.find(|c: char| !c.is_numeric()).unwrap_or(after.len());
            after[..end].parse().ok()
        } else {
            None
        }
    }

    /// Extract resolution from m3u8 line
    fn extract_resolution(&self, line: &str) -> Option<String> {
        if let Some(start) = line.find("RESOLUTION=") {
            let after = &line[start + 11..];
            let end = after.find(|c: char| c == ',' || c == ' ').unwrap_or(after.len());
            Some(after[..end].to_string())
        } else {
            None
        }
    }

    /// Resolve relative URL to absolute
    fn resolve_url(&self, base: &str, relative: &str) -> String {
        if relative.starts_with("http") {
            relative.to_string()
        } else if relative.starts_with("//") {
            format!("https:{}", relative)
        } else if relative.starts_with("/") {
            // Extract base domain
            if let Some(domain_end) = base[8..].find('/') {
                format!("{}{}", &base[..8 + domain_end], relative)
            } else {
                format!("{}{}", base, relative)
            }
        } else {
            // Relative to current directory
            if let Some(last_slash) = base.rfind('/') {
                format!("{}/{}", &base[..last_slash], relative)
            } else {
                relative.to_string()
            }
        }
    }

    /// Sanitize URL by removing tracking parameters
    pub fn sanitize_url(url: &str) -> String {
        // Remove common tracking parameters
        let tracking_params = ["utm_source", "utm_medium", "utm_campaign", "fbclid", "gclid"];
        
        let mut sanitized = url.to_string();
        for param in &tracking_params {
            sanitized = sanitized
                .replace(&format!("&{}=", param), "")
                .replace(&format!("?{}=", param), "?");
        }
        
        // Remove trailing ? or &
        sanitized = sanitized.trim_end_matches('?').trim_end_matches('&').to_string();
        
        sanitized
    }

    /// Validate that a stream URL is accessible
    pub async fn validate_stream(url: &str) -> Result<bool> {
        let client = reqwest::Client::builder()
            .timeout(StdDuration::from_secs(5))
            .build()
            .map_err(|e| StreamMaxError::Scraper(format!("Failed to create client: {}", e)))?;

        match client.head(url).send().await {
            Ok(response) => Ok(response.status().is_success()),
            Err(_) => Ok(false),
        }
    }
}

impl Default for StreamProcessor {
    fn default() -> Self {
        Self::new()
    }
}
