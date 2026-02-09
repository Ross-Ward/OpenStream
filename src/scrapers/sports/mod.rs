// Sports scrapers will be implemented here
// Starting with a simple example scraper

pub mod example;
pub mod sportsurge;
pub mod streameast;
pub mod totalsportek;

pub use sportsurge::SportSurgeScraper;
pub use streameast::StreamEastScraper;
pub use totalsportek::TotalSportekScraper;
