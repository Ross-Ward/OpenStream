// Library exports
pub mod core;
pub mod db;
pub mod scrapers;
pub mod security;
pub mod server;

// Re-export commonly used types
pub use core::{
    types::{Event, StreamLink, ContentType, StreamQuality, EventStatus},
    error::{StreamMaxError, Result},
    config::Config,
};
