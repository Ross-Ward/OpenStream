pub mod cache;
pub mod models;

use sqlx::{sqlite::SqlitePool, Pool, Sqlite};
use crate::core::{Result, StreamMaxError};

pub type DbPool = Pool<Sqlite>;

/// Initialize the database connection pool
pub async fn init_database(database_url: &str) -> Result<DbPool> {
    // Create data directory if it doesn't exist
    if let Some(parent) = std::path::Path::new(database_url.trim_start_matches("sqlite:")).parent() {
        std::fs::create_dir_all(parent)?;
    }

    let pool = SqlitePool::connect(database_url).await?;
    
    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|e| StreamMaxError::Database(sqlx::Error::Migrate(Box::new(e))))?;
    
    Ok(pool)
}
