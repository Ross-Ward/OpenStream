use streammax::{
    core::config::Config,
    db::init_database,
    server::Server,
};
use tracing::{info, error};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "streammax=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    info!("🚀 Starting StreamMax...");

    // Load configuration
    let config = Config::from_env()?;
    info!("📋 Configuration loaded");
    info!("   Brand: {}", config.brand.display_name);
    info!("   Server: {}:{}", config.server.host, config.server.port);

    // Initialize database
    info!("💾 Initializing database...");
    let db_pool = init_database(&config.database_url).await?;
    info!("✅ Database ready");

    // Start server
    info!("🌐 Starting web server...");
    let server = Server::new(config, db_pool);
    
    server.run().await.map_err(|e| {
        error!("❌ Server error: {}", e);
        anyhow::anyhow!(e.to_string())
    })?;

    Ok(())
}
