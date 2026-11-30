// src/config.rs
// Centralized application configuration loaded from environment variables

use thiserror::Error;

/// Errors returned when loading or validating [`AppConfig`].
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Missing required environment variable: {0}")]
    MissingVar(&'static str),

    #[error("Invalid value for {key}: {reason}")]
    InvalidValue { key: &'static str, reason: String },

    #[error("DB_MIN_CONNECTIONS ({min}) cannot exceed DB_MAX_CONNECTIONS ({max})")]
    InvalidPoolBounds { min: u32, max: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogFormat {
    Pretty,
    Json,
}

impl LogFormat {
    fn from_str(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "json" => Self::Json,
            _ => Self::Pretty,
        }
    }
}

/// Runtime configuration for the HTTP server, database pool, and middleware stack.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub port: u16,
    pub enable_swagger: bool,
    pub cors_allowed_origins: Vec<String>,
    pub request_timeout_secs: u64,
    pub body_limit_bytes: usize,
    pub rate_limit_per_second: u64,
    pub rate_limit_burst: u32,
    pub max_concurrent_requests: usize,
    pub db_max_connections: u32,
    pub db_min_connections: u32,
    pub log_format: LogFormat,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            database_url: String::new(),
            port: 3000,
            enable_swagger: true,
            cors_allowed_origins: Vec::new(),
            request_timeout_secs: 15,
            body_limit_bytes: 1_048_576, // 1 MiB
            rate_limit_per_second: 60,
            rate_limit_burst: 120,
            max_concurrent_requests: 256,
            db_max_connections: 10,
            db_min_connections: 2,
            log_format: LogFormat::Pretty,
        }
    }
}

impl AppConfig {
    /// Load configuration from environment variables with validated defaults.
    pub fn from_env() -> Result<Self, ConfigError> {
        let defaults = Self::default();

        let database_url =
            std::env::var("DATABASE_URL").map_err(|_| ConfigError::MissingVar("DATABASE_URL"))?;

        let port = parse_env_or("PORT", defaults.port)?;
        let enable_swagger = parse_bool_env("ENABLE_SWAGGER", defaults.enable_swagger);
        let cors_allowed_origins = std::env::var("CORS_ALLOWED_ORIGINS")
            .unwrap_or_default()
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .collect();

        let request_timeout_secs =
            parse_positive_env("REQUEST_TIMEOUT_SECS", defaults.request_timeout_secs)?;
        let body_limit_bytes = parse_positive_env("BODY_LIMIT_BYTES", defaults.body_limit_bytes)?;
        let rate_limit_per_second =
            parse_positive_env("RATE_LIMIT_RPS", defaults.rate_limit_per_second)?;
        let rate_limit_burst = parse_positive_env("RATE_LIMIT_BURST", defaults.rate_limit_burst)?;
        let max_concurrent_requests =
            parse_positive_env("MAX_CONCURRENT_REQUESTS", defaults.max_concurrent_requests)?;
        let db_max_connections =
            parse_positive_env("DB_MAX_CONNECTIONS", defaults.db_max_connections)?;
        let db_min_connections = parse_env_or("DB_MIN_CONNECTIONS", defaults.db_min_connections)?;

        if db_min_connections > db_max_connections {
            return Err(ConfigError::InvalidPoolBounds {
                min: db_min_connections,
                max: db_max_connections,
            });
        }

        let log_format = std::env::var("LOG_FORMAT")
            .map(|v| LogFormat::from_str(&v))
            .unwrap_or(defaults.log_format);

        Ok(Self {
            database_url,
            port,
            enable_swagger,
            cors_allowed_origins,
            request_timeout_secs,
            body_limit_bytes,
            rate_limit_per_second,
            rate_limit_burst,
            max_concurrent_requests,
            db_max_connections,
            db_min_connections,
            log_format,
        })
    }
}

fn parse_env_or<T>(key: &'static str, default: T) -> Result<T, ConfigError>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match std::env::var(key) {
        Ok(raw) if !raw.trim().is_empty() => {
            raw.trim()
                .parse::<T>()
                .map_err(|err| ConfigError::InvalidValue {
                    key,
                    reason: err.to_string(),
                })
        }
        _ => Ok(default),
    }
}

fn parse_positive_env<T>(key: &'static str, default: T) -> Result<T, ConfigError>
where
    T: std::str::FromStr + PartialOrd + From<u8>,
    T::Err: std::fmt::Display,
{
    let val = parse_env_or(key, default)?;
    if val < T::from(1) {
        return Err(ConfigError::InvalidValue {
            key,
            reason: "must be at least 1".to_string(),
        });
    }
    Ok(val)
}

pub(crate) fn parse_bool_env(key: &str, default: bool) -> bool {
    std::env::var(key)
        .map(|v| !matches!(v.trim().to_ascii_lowercase().as_str(), "false" | "0" | "no"))
        .unwrap_or(default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_has_sane_production_bounds() {
        let cfg = AppConfig::default();
        assert_eq!(cfg.port, 3000);
        assert_eq!(cfg.request_timeout_secs, 15);
        assert_eq!(cfg.body_limit_bytes, 1_048_576);
        assert_eq!(cfg.rate_limit_per_second, 60);
        assert_eq!(cfg.rate_limit_burst, 120);
        assert_eq!(cfg.max_concurrent_requests, 256);
        assert!(cfg.db_min_connections <= cfg.db_max_connections);
    }

    #[test]
    fn log_format_parses_json_and_falls_back_to_pretty() {
        assert_eq!(LogFormat::from_str("json"), LogFormat::Json);
        assert_eq!(LogFormat::from_str("JSON"), LogFormat::Json);
        assert_eq!(LogFormat::from_str("pretty"), LogFormat::Pretty);
        assert_eq!(LogFormat::from_str("unknown"), LogFormat::Pretty);
    }
}
