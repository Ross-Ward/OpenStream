use chrono::{DateTime, Utc, Duration};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Content type for the streaming platform
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ContentType {
    Sports,
    Movies,
    Series,
    TV,
    Anime,
    Music,
    Education,
}

impl ContentType {
    pub fn as_str(&self) -> &str {
        match self {
            ContentType::Sports => "sports",
            ContentType::Movies => "movies",
            ContentType::Series => "series",
            ContentType::TV => "tv",
            ContentType::Anime => "anime",
            ContentType::Music => "music",
            ContentType::Education => "education",
        }
    }
}

/// Event status (live, upcoming, or finished)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EventStatus {
    Live,      // Currently happening
    Upcoming,  // Starts in future
    Finished,  // Already ended
}

impl EventStatus {
    pub fn as_str(&self) -> &str {
        match self {
            EventStatus::Live => "live",
            EventStatus::Upcoming => "upcoming",
            EventStatus::Finished => "finished",
        }
    }
}

/// Stream quality levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StreamQuality {
    #[serde(rename = "SD")]
    SD,
    #[serde(rename = "HD")]
    HD,
    #[serde(rename = "Full HD")]
    FullHD,
    #[serde(rename = "4K")]
    UHD4K,
    #[serde(rename = "Unknown")]
    Unknown,
}

impl StreamQuality {
    pub fn from_str(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "SD" | "480P" => StreamQuality::SD,
            "HD" | "720P" => StreamQuality::HD,
            "FULL HD" | "1080P" | "FHD" => StreamQuality::FullHD,
            "4K" | "2160P" | "UHD" => StreamQuality::UHD4K,
            _ => StreamQuality::Unknown,
        }
    }

    pub fn as_str(&self) -> &str {
        match self {
            StreamQuality::SD => "SD",
            StreamQuality::HD => "HD",
            StreamQuality::FullHD => "Full HD",
            StreamQuality::UHD4K => "4K",
            StreamQuality::Unknown => "Unknown",
        }
    }
}

/// A streaming link for an event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamLink {
    /// Name of the streaming service/provider
    pub streamer: String,
    
    /// Display name for the link
    pub link_name: String,
    
    /// The actual stream URL
    pub url: String,
    
    /// Stream quality
    pub quality: StreamQuality,
    
    /// Language of the stream
    pub language: String,
    
    /// Number of ads (0 = no ads)
    pub ads: u8,
    
    /// Whether mobile is supported
    pub mobile_supported: bool,
    
    /// Optional note about the stream (e.g., "May require VPN")
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    
    /// Optional referer header needed for the stream
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referer: Option<String>,
    
    /// Additional headers needed for the stream
    #[serde(skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
}

impl StreamLink {
    pub fn new(streamer: String, url: String) -> Self {
        Self {
            streamer,
            link_name: "Stream".to_string(),
            url,
            quality: StreamQuality::Unknown,
            language: "en".to_string(),
            ads: 0,
            mobile_supported: true,
            note: None,
            referer: None,
            headers: None,
        }
    }

    pub fn with_quality(mut self, quality: StreamQuality) -> Self {
        self.quality = quality;
        self
    }

    pub fn with_language(mut self, language: String) -> Self {
        self.language = language;
        self
    }

    pub fn with_note(mut self, note: String) -> Self {
        self.note = Some(note);
        self
    }
}

/// Stream type classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StreamType {
    #[serde(rename = "hls")]
    HLS,      // m3u8 playlists
    #[serde(rename = "mp4")]
    MP4,      // Direct MP4
    #[serde(rename = "webm")]
    WEBM,     // WebM format
    #[serde(rename = "embed")]
    Embed,    // Embed URL (needs extraction)
    #[serde(rename = "unknown")]
    Unknown,
}

impl StreamType {
    pub fn from_url(url: &str) -> Self {
        let url_lower = url.to_lowercase();
        if url_lower.contains(".m3u8") || url_lower.contains("hls") {
            StreamType::HLS
        } else if url_lower.contains(".mp4") {
            StreamType::MP4
        } else if url_lower.contains(".webm") {
            StreamType::WEBM
        } else if url_lower.contains("embed") || url_lower.contains("iframe") {
            StreamType::Embed
        } else {
            StreamType::Unknown
        }
    }
}

/// Stream variant (for different qualities)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamVariant {
    pub quality: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bandwidth: Option<u32>,
}

/// Processed stream information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StreamInfo {
    pub video_url: String,
    pub stream_type: StreamType,
    pub variants: Vec<StreamVariant>,
    pub requires_proxy: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub referer: Option<String>,
}

/// Category/League information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub sport: String,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub logo: Option<String>,
}

/// A streaming event (sports match, movie, episode, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    /// Unique identifier
    pub id: String,
    
    /// Event title/name
    pub title: String,
    
    /// Content type
    pub content_type: ContentType,
    
    /// When the event starts/started
    pub commence_time: DateTime<Utc>,
    
    /// Available stream links
    pub streams: Vec<StreamLink>,
    
    /// Category/league information
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<Category>,
    
    /// Thumbnail image URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
    
    /// Source website
    pub source: String,
    
    /// Original event page URL
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    
    /// Additional metadata
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<HashMap<String, String>>,
    
    /// For sports: home team
    #[serde(skip_serializing_if = "Option::is_none")]
    pub home_team: Option<String>,
    
    /// For sports: away team
    #[serde(skip_serializing_if = "Option::is_none")]
    pub away_team: Option<String>,
    
    /// Venue/location
    #[serde(skip_serializing_if = "Option::is_none")]
    pub venue: Option<String>,
}

impl Event {
    pub fn new(id: String, title: String, content_type: ContentType, source: String) -> Self {
        Self {
            id,
            title,
            content_type,
            commence_time: Utc::now(),
            streams: Vec::new(),
            category: None,
            thumbnail: None,
            source,
            url: None,
            metadata: None,
            home_team: None,
            away_team: None,
            venue: None,
        }
    }

    pub fn add_stream(&mut self, stream: StreamLink) {
        self.streams.push(stream);
    }

    /// Get the current status of the event
    pub fn get_status(&self) -> EventStatus {
        let now = Utc::now();
        let event_time = self.commence_time;
        
        // If event started more than 3 hours ago, it's finished
        if now > event_time + Duration::hours(3) {
            return EventStatus::Finished;
        }
        
        // If event started within last 3 hours, it's live
        if now >= event_time && now <= event_time + Duration::hours(3) {
            return EventStatus::Live;
        }
        
        // Otherwise it's upcoming
        EventStatus::Upcoming
    }
    
    pub fn is_live(&self) -> bool {
        matches!(self.get_status(), EventStatus::Live)
    }

    pub fn is_upcoming(&self) -> bool {
        matches!(self.get_status(), EventStatus::Upcoming)
    }
    
    pub fn is_finished(&self) -> bool {
        matches!(self.get_status(), EventStatus::Finished)
    }
}

/// Filter criteria for events
#[derive(Debug, Clone, Default, Deserialize)]
pub struct EventFilter {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<ContentType>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub league: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub search: Option<String>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub live_only: Option<bool>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub upcoming_only: Option<bool>,
    
    #[serde(skip_serializing_if = "Option::is_none")]
    pub include_finished: Option<bool>,
    
    #[serde(default = "default_limit")]
    pub limit: usize,
    
    #[serde(default)]
    pub offset: usize,
}

fn default_limit() -> usize {
    50
}

impl EventFilter {
    pub fn matches(&self, event: &Event) -> bool {
        // Filter out finished events by default (unless explicitly included)
        if !self.include_finished.unwrap_or(false) && event.is_finished() {
            return false;
        }
        
        // Content type filter
        if let Some(ct) = self.content_type {
            if event.content_type != ct {
                return false;
            }
        }

        // Category (Sport) filter
        if let Some(ref sport_filter) = self.category {
            if let Some(ref event_cat) = event.category {
                if !event_cat.sport.to_lowercase().contains(&sport_filter.to_lowercase()) {
                    return false;
                }
            } else {
                return false;
            }
        }
        
        // League filter
        if let Some(ref league_filter) = self.league {
            if let Some(ref event_cat) = event.category {
                if !event_cat.name.to_lowercase().contains(&league_filter.to_lowercase()) {
                    return false;
                }
            } else {
                return false;
            }
        }

        // Search filter
        if let Some(ref search) = self.search {
            let search_lower = search.to_lowercase();
            if !event.title.to_lowercase().contains(&search_lower) {
                return false;
            }
        }

        // Live only filter
        if self.live_only == Some(true) && !event.is_live() {
            return false;
        }

        // Upcoming only filter
        if self.upcoming_only == Some(true) && !event.is_upcoming() {
            return false;
        }

        true
    }
}
