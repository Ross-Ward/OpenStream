pub mod middleware;
pub mod routes;
pub mod stream_routes;

use axum::{
    Router,
    routing::get,
};
use tower_http::{
    cors::CorsLayer,
    compression::CompressionLayer,
    trace::TraceLayer,
    services::ServeDir,
};
use std::net::SocketAddr;
use crate::{core::config::Config, db::DbPool};
use crate::core::Result;
use std::sync::{Arc, RwLock};
use crate::core::types::Event;

pub struct Server {
    config: Config,
    db: DbPool,
}

impl Server {
    pub fn new(config: Config, db: DbPool) -> Self {
        Self { config, db }
    }

    pub async fn run(self) -> Result<()> {
        // Extract config values before self is moved
        let host = self.config.server.host.clone();
        let port = self.config.server.port;
        
        let app = self.create_router();

        let addr = SocketAddr::from((
            host.parse::<std::net::IpAddr>()
                .unwrap_or(std::net::IpAddr::V4(std::net::Ipv4Addr::new(127, 0, 0, 1))),
            port,
        ));

        tracing::info!("🚀 Server listening on http://{}", addr);

        let listener = tokio::net::TcpListener::bind(&addr).await?;
        axum::serve(listener, app).await?;

        Ok(())
    }

    fn create_router(self) -> Router {
        Router::new()
            // API routes
            .route("/api/health", get(routes::health))
            .route("/api/events", get(routes::get_events))
            .route("/api/events/:id", get(routes::get_event))
            // Stream proxy routes
            .route("/api/stream/proxy", get(stream_routes::proxy_stream))
            .route("/api/stream/validate", get(stream_routes::validate_stream))
            .route("/api/stream/video", get(stream_routes::proxy_video))
            // Serve static files from public directory
            .nest_service("/", ServeDir::new("public"))
            .layer(CompressionLayer::new())
            .layer(CorsLayer::permissive())
            .layer(TraceLayer::new_for_http())
            .with_state(AppState {
                config: self.config,
                db: self.db,
                event_cache: Arc::new(RwLock::new(Vec::new())),
            })
    }
}



#[derive(Clone)]
pub struct AppState {
    pub config: Config,
    pub db: DbPool,
    pub event_cache: Arc<RwLock<Vec<Event>>>,
}
