// src/db/pool.rs
// Database connection pool management

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

/// Create a PostgreSQL connection pool with default production-ready settings.
pub async fn create_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    create_pool_with_bounds(database_url, 2, 10).await
}

/// Create a PostgreSQL connection pool with explicit `min_connections` and `max_connections` bounds.
pub async fn create_pool_with_bounds(
    database_url: &str,
    min_connections: u32,
    max_connections: u32,
) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        // Maximum connections in the pool
        // Adjust based on your database server capacity
        .max_connections(max_connections)
        // Minimum idle connections to maintain
        .min_connections(min_connections)
        // How long to wait for a connection before timing out
        .acquire_timeout(Duration::from_secs(5))
        // Maximum lifetime of a connection
        // Helps prevent issues with stale connections
        .max_lifetime(Duration::from_secs(30 * 60))
        // How long a connection can be idle before being closed
        .idle_timeout(Duration::from_secs(10 * 60))
        .connect(database_url)
        .await
}
