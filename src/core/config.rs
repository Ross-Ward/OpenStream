use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::core::{ContentType, StreamMaxError, Result};

/// Main application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub database_url: String,
    pub brand: BrandConfig,
    pub scrapers: Vec<String>,
    pub cache: CacheConfig,
    pub security: SecurityConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub enable_https: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandConfig {
    pub name: String,
    pub display_name: String,
    pub tagline: String,
    pub content_type: ContentType,
    pub theme: ThemeConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub primary_color: String,
    pub secondary_color: String,
    pub accent_color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheConfig {
    pub ttl_seconds: u64,
    pub max_size_mb: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub rate_limit_per_minute: u32,
    pub cors_allowed_origins: Vec<String>,
}

impl Config {
    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        let brand_name = std::env::var("DEFAULT_BRAND")
            .unwrap_or_else(|_| "opensports".to_string());
        
        let brand = Self::load_brand_config(&brand_name)?;

        Ok(Config {
            server: ServerConfig {
                host: std::env::var("SERVER_HOST")
                    .unwrap_or_else(|_| "127.0.0.1".to_string()),
                port: std::env::var("SERVER_PORT")
                    .unwrap_or_else(|_| "3000".to_string())
                    .parse()
                    .map_err(|_| StreamMaxError::Config("Invalid SERVER_PORT".to_string()))?,
                enable_https: std::env::var("ENABLE_HTTPS")
                    .unwrap_or_else(|_| "false".to_string())
                    .parse()
                    .unwrap_or(false),
            },
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite:./data/streammax.db".to_string()),
            brand,
            scrapers: vec![], // Will be loaded from brand config
            cache: CacheConfig {
                ttl_seconds: std::env::var("CACHE_TTL_SECONDS")
                    .unwrap_or_else(|_| "300".to_string())
                    .parse()
                    .unwrap_or(300),
                max_size_mb: std::env::var("CACHE_MAX_SIZE_MB")
                    .unwrap_or_else(|_| "100".to_string())
                    .parse()
                    .unwrap_or(100),
            },
            security: SecurityConfig {
                rate_limit_per_minute: std::env::var("RATE_LIMIT_REQUESTS_PER_MINUTE")
                    .unwrap_or_else(|_| "60".to_string())
                    .parse()
                    .unwrap_or(60),
                cors_allowed_origins: std::env::var("CORS_ALLOWED_ORIGINS")
                    .unwrap_or_else(|_| "http://localhost:3000".to_string())
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .collect(),
            },
        })
    }

    /// Load brand configuration from TOML file
    fn load_brand_config(brand_name: &str) -> Result<BrandConfig> {
        let brand_path = PathBuf::from("brands")
            .join(brand_name)
            .join("brand.toml");

        if !brand_path.exists() {
            // Return default brand config if file doesn't exist
            return Ok(BrandConfig {
                name: brand_name.to_string(),
                display_name: "StreamMax".to_string(),
                tagline: "Stream Everything, Everywhere".to_string(),
                content_type: ContentType::Sports,
                theme: ThemeConfig {
                    primary_color: "#FF6B35".to_string(),
                    secondary_color: "#004E89".to_string(),
                    accent_color: "#F7931E".to_string(),
                },
            });
        }

        let content = std::fs::read_to_string(&brand_path)
            .map_err(|e| StreamMaxError::Config(format!("Failed to read brand config: {}", e)))?;
        
        let config: BrandConfigFile = toml::from_str(&content)
            .map_err(|e| StreamMaxError::Config(format!("Failed to parse brand config: {}", e)))?;

        Ok(BrandConfig {
            name: config.brand.name,
            display_name: config.brand.display_name,
            tagline: config.brand.tagline,
            content_type: config.brand.content_type,
            theme: config.theme,
        })
    }
}

/// Brand configuration file format
#[derive(Debug, Deserialize)]
struct BrandConfigFile {
    brand: BrandInfo,
    theme: ThemeConfig,
}

#[derive(Debug, Deserialize)]
struct BrandInfo {
    name: String,
    display_name: String,
    tagline: String,
    content_type: ContentType,
}
