//! `axum_api` — Production-ready Axum REST API starter library.
//!
//! # Modules
//! - [`app`]: Router assembly and production middleware (rate limiting, concurrency, security headers, CORS, tracing).
//! - [`config`]: Environment-based [`config::AppConfig`] loading and validation.
//! - [`db`]: PostgreSQL connection pool and [`db::tasks::TaskRepository`].
//! - [`error`]: Centralized [`error::AppError`] to HTTP JSON response mapping.
//! - [`handlers`]: Request handlers, validation, and [`handlers::tasks::AppState`].
//! - [`models`]: Domain models and request/response DTOs.
//! - [`routes`]: Route definitions and OpenAPI (`utoipa`) specification.

pub mod app;
pub mod config;
pub mod db;
pub mod error;
pub mod handlers;
pub mod models;
pub mod routes;
