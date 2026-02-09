use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{Html, IntoResponse, Json},
};
use serde_json::json;
use crate::core::EventFilter;
use super::AppState;

/// Root endpoint - serves the frontend
pub async fn index() -> Html<&'static str> {
    Html(r#"
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>StreamMax</title>
    <style>
        body {
            font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, Oxygen, Ubuntu, Cantarell, sans-serif;
            margin: 0;
            padding: 0;
            background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
            min-height: 100vh;
            display: flex;
            align-items: center;
            justify-content: center;
            color: white;
        }
        .container {
            text-align: center;
            padding: 2rem;
        }
        h1 {
            font-size: 4rem;
            margin: 0;
            text-shadow: 2px 2px 4px rgba(0,0,0,0.3);
        }
        p {
            font-size: 1.5rem;
            opacity: 0.9;
        }
        .status {
            background: rgba(255,255,255,0.2);
            backdrop-filter: blur(10px);
            padding: 1rem 2rem;
            border-radius: 10px;
            margin-top: 2rem;
            display: inline-block;
        }
    </style>
</head>
<body>
    <div class="container">
        <h1>🚀 StreamMax</h1>
        <p>Modular Streaming Platform Template</p>
        <div class="status">
            ✅ Server is running
        </div>
        <p style="margin-top: 2rem; font-size: 1rem;">
            API: <a href="/api/health" style="color: #fff;">/api/health</a> | 
            <a href="/api/events" style="color: #fff;">/api/events</a>
        </p>
    </div>
</body>
</html>
    "#)
}

/// Health check endpoint
pub async fn health(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({
        "status": "ok",
        "brand": state.config.brand.display_name,
        "version": env!("CARGO_PKG_VERSION"),
    }))
}

/// Get all events with optional filtering
/// Get all events with optional filtering
pub async fn get_events(
    State(_state): State<AppState>,
    Query(filter): Query<EventFilter>,
) -> impl IntoResponse {
    use crate::scrapers::{Scraper, SportSurgeScraper, StreamEastScraper, TotalSportekScraper};

    tracing::info!("Fetching events from all scrapers");
    
    // Initialize scrapers
    let ss_scraper = SportSurgeScraper::new();
    let se_scraper = StreamEastScraper::new();
    let ts_scraper = TotalSportekScraper::new();
    
    // Run scrapers concurrently
    let (ss_result, se_result, ts_result) = tokio::join!(
        ss_scraper.scrape(),
        se_scraper.scrape(),
        ts_scraper.scrape()
    );
    
    let mut all_events = Vec::new();
    let mut errors = Vec::new();
    
    // Process SportSurge results
    match ss_result {
        Ok(events) => {
            tracing::info!("[SportSurge] Scraped {} events", events.len());
            all_events.extend(events);
        }
        Err(e) => {
            tracing::error!("[SportSurge] Failed: {}", e);
            errors.push(format!("SportSurge: {}", e));
        }
    }
    
    // Process StreamEast results
    match se_result {
        Ok(events) => {
            tracing::info!("[StreamEast] Scraped {} events", events.len());
            all_events.extend(events);
        }
        Err(e) => {
            tracing::error!("[StreamEast] Failed: {}", e);
            errors.push(format!("StreamEast: {}", e));
        }
    }

    // Process TotalSportek results
    match ts_result {
        Ok(events) => {
            tracing::info!("[TotalSportek] Scraped {} events", events.len());
            all_events.extend(events);
        }
        Err(e) => {
            tracing::error!("[TotalSportek] Failed: {}", e);
            errors.push(format!("TotalSportek: {}", e));
        }
    }
    
    // Apply filters
    let initial_count = all_events.len();
    all_events.retain(|e| filter.matches(e));
    tracing::info!("Filtered {} events -> {} events", initial_count, all_events.len());
    
    // Sort by commence time
    all_events.sort_by(|a, b| a.commence_time.cmp(&b.commence_time));

    // Update cache
    if let Ok(mut cache) = _state.event_cache.write() {
        *cache = all_events.clone();
        tracing::info!("Updated event cache with {} events", cache.len());
    }
    
    // Apply pagination
    let total = all_events.len();
    let paginated_events: Vec<_> = all_events
        .into_iter()
        .skip(filter.offset)
        .take(filter.limit)
        .collect();

    Json(json!({
        "events": paginated_events,
        "total": total,
        "limit": filter.limit,
        "offset": filter.offset,
        "source": "Aggregated (SportSurge, StreamEast, TotalSportek)",
        "errors": errors,
    }))
}

/// Get a specific event by ID
pub async fn get_event(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    use crate::scrapers::{Scraper, SportSurgeScraper, StreamEastScraper, TotalSportekScraper};
    use crate::core::StreamProcessor;

    // Lookup in cache
    let event_opt = {
        let cache = state.event_cache.read().unwrap();
        cache.iter().find(|e| e.id == id).cloned()
    };

    if let Some(mut event) = event_opt {
        // Determine which scraper to use
        let streams = if event.source == "TotalSportek" {
            let scraper = TotalSportekScraper::new();
            if let Some(url) = &event.url {
                match scraper.scrape_streams(url).await {
                    Ok(raw_streams) => {
                        // Process streams through StreamProcessor
                        let mut processor = StreamProcessor::new();
                        let mut processed_streams = Vec::new();
                        
                        for stream in raw_streams {
                            // Try to extract actual video URL
                            match processor.extract_stream_url(&stream.url).await {
                                Ok(stream_info) => {
                                    // Create a new StreamLink with the extracted video URL
                                    processed_streams.push(crate::core::types::StreamLink {
                                        streamer: stream.streamer,
                                        link_name: stream.link_name,
                                        url: stream_info.video_url,
                                        quality: stream.quality,
                                        language: stream.language,
                                        ads: stream.ads,
                                        mobile_supported: stream.mobile_supported,
                                        note: stream.note,
                                        referer: stream_info.referer,
                                        headers: stream.headers,
                                    });
                                }
                                Err(e) => {
                                    tracing::warn!("Failed to process stream {}: {}", stream.url, e);
                                    // Keep original stream as fallback
                                    processed_streams.push(stream);
                                }
                            }
                        }
                        
                        processed_streams
                    }
                    Err(e) => {
                        tracing::error!("Failed to scrape streams: {}", e);
                        Vec::new()
                    }
                }
            } else {
                Vec::new()
            }
        } else if event.source == "SportSurge" {
             // SportSurge scraping logic here (if applicable)
             // For now return existing streams or implement specific logic
             event.streams.clone()
        } else {
             // Default fallback
             event.streams.clone()
        };

        event.streams = streams;

        return (
            StatusCode::OK,
            Json(event),
        ).into_response();
    }

    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "error": "Event not found",
            "id": id,
            "message": "Try refreshing the event list first",
        }))
    ).into_response()
}
