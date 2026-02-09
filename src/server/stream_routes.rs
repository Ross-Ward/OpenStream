use axum::{
    extract::Query,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use crate::core::StreamProcessor;

/// Query parameters for stream proxy
#[derive(Debug, Deserialize)]
pub struct ProxyParams {
    pub url: String,
}

/// Query parameters for stream validation
#[derive(Debug, Deserialize)]
pub struct ValidateParams {
    pub url: String,
}

/// Response for stream validation
#[derive(Debug, Serialize)]
pub struct ValidationResponse {
    pub status: String,
    pub accessible: bool,
}

/// Proxy a stream URL - extracts actual video URL from embed pages
pub async fn proxy_stream(
    Query(params): Query<ProxyParams>,
) -> impl IntoResponse {
    tracing::info!("[Proxy] Processing stream URL: {}", params.url);

    let mut processor = StreamProcessor::new();
    
    match processor.extract_stream_url(&params.url).await {
        Ok(stream_info) => {
            (
                StatusCode::OK,
                Json(json!({
                    "success": true,
                    "stream": stream_info,
                }))
            ).into_response()
        }
        Err(e) => {
            tracing::error!("[Proxy] Failed to extract stream: {}", e);
            (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "success": false,
                    "error": format!("Failed to extract stream: {}", e),
                }))
            ).into_response()
        }
    }
}

/// Validate if a stream URL is accessible
pub async fn validate_stream(
    Query(params): Query<ValidateParams>,
) -> impl IntoResponse {
    tracing::info!("[Validate] Checking stream: {}", params.url);

    let accessible = StreamProcessor::validate_stream(&params.url)
        .await
        .unwrap_or(false);

    let status = if accessible { "live" } else { "offline" };

    Json(ValidationResponse {
        status: status.to_string(),
        accessible,
    })
}

/// Proxy actual video content with CORS headers
pub async fn proxy_video(
    Query(params): Query<ProxyParams>,
) -> Response {
    tracing::info!("[VideoProxy] Proxying video: {}", params.url);

    // Fetch the video content
    let client = reqwest::Client::new();
    
    match client.get(&params.url).send().await {
        Ok(response) => {
            let content_type = response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("application/octet-stream")
                .to_string();

            match response.bytes().await {
                Ok(bytes) => {
                    (
                        StatusCode::OK,
                        [
                            ("content-type", content_type.as_str()),
                            ("access-control-allow-origin", "*"),
                            ("access-control-allow-methods", "GET, OPTIONS"),
                            ("cache-control", "public, max-age=3600"),
                        ],
                        bytes,
                    ).into_response()
                }
                Err(e) => {
                    tracing::error!("[VideoProxy] Failed to read response: {}", e);
                    (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Json(json!({
                            "error": "Failed to read video content"
                        }))
                    ).into_response()
                }
            }
        }
        Err(e) => {
            tracing::error!("[VideoProxy] Failed to fetch video: {}", e);
            (
                StatusCode::BAD_GATEWAY,
                Json(json!({
                    "error": format!("Failed to fetch video: {}", e)
                }))
            ).into_response()
        }
    }
}
