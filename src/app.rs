// src/app.rs
// Production-ready Axum router and middleware stack

use axum::{
    Router,
    extract::{ConnectInfo, Request},
    http::{HeaderName, HeaderValue, Method, StatusCode, header},
    response::Response,
};
use std::net::SocketAddr;
use std::time::Duration;
use tower::limit::ConcurrencyLimitLayer;
use tower_governor::{
    GovernorLayer, errors::GovernorError, governor::GovernorConfigBuilder,
    key_extractor::KeyExtractor,
};
use tower_http::{
    cors::{AllowOrigin, Any, CorsLayer},
    limit::RequestBodyLimitLayer,
    request_id::{MakeRequestId, PropagateRequestIdLayer, RequestId, SetRequestIdLayer},
    set_header::SetResponseHeaderLayer,
    timeout::TimeoutLayer,
    trace::TraceLayer,
};
use tracing::Span;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::handlers::tasks::AppState;
use crate::routes::tasks::{api_routes, health_routes};

#[derive(Clone, Copy)]
struct MakeRequestUuid;

impl MakeRequestId for MakeRequestUuid {
    fn make_request_id<B>(&mut self, _request: &Request<B>) -> Option<RequestId> {
        let id = Uuid::new_v4().to_string();
        HeaderValue::from_str(&id).ok().map(RequestId::new)
    }
}

/// Extracts a rate-limiting key from `X-Forwarded-For`, `X-Real-IP`, `ConnectInfo<SocketAddr>`,
/// or falls back to `127.0.0.1` for local/in-process test requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientIpKeyExtractor;

impl KeyExtractor for ClientIpKeyExtractor {
    type Key = String;

    fn extract<T>(&self, req: &Request<T>) -> Result<Self::Key, GovernorError> {
        if let Some(forwarded) = req
            .headers()
            .get("x-forwarded-for")
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Ok(forwarded.to_string());
        }

        if let Some(real_ip) = req
            .headers()
            .get("x-real-ip")
            .and_then(|v| v.to_str().ok())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Ok(real_ip.to_string());
        }

        if let Some(ConnectInfo(addr)) = req.extensions().get::<ConnectInfo<SocketAddr>>() {
            return Ok(addr.ip().to_string());
        }

        Ok("127.0.0.1".to_string())
    }
}

fn build_cors_layer(allowed_origins: &[String]) -> CorsLayer {
    let methods = [
        Method::GET,
        Method::POST,
        Method::PATCH,
        Method::DELETE,
        Method::OPTIONS,
    ];
    let headers = [
        header::CONTENT_TYPE,
        header::AUTHORIZATION,
        HeaderName::from_static("x-request-id"),
    ];

    if allowed_origins.iter().any(|o| o == "*") {
        return CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(methods)
            .allow_headers(headers);
    }

    let parsed: Vec<HeaderValue> = allowed_origins
        .iter()
        .filter_map(|origin| match HeaderValue::from_str(origin) {
            Ok(val) => Some(val),
            Err(err) => {
                tracing::warn!("Ignoring invalid CORS origin '{origin}': {err}");
                None
            }
        })
        .collect();

    if parsed.is_empty() {
        CorsLayer::new()
            .allow_methods(methods)
            .allow_headers(headers)
    } else {
        CorsLayer::new()
            .allow_origin(AllowOrigin::list(parsed))
            .allow_methods(methods)
            .allow_headers(headers)
    }
}

/// Build the full Axum application router with production middleware:
/// rate limiting, concurrency limits, request body size limits, timeouts,
/// CORS, security headers, request ID propagation, and structured HTTP tracing.
pub fn build_app(state: AppState, config: &AppConfig) -> Router {
    let replenish_interval_ms = (1000 / config.rate_limit_per_second.max(1)).max(1);
    let governor_conf = std::sync::Arc::new(
        GovernorConfigBuilder::default()
            .key_extractor(ClientIpKeyExtractor)
            .per_millisecond(replenish_interval_ms)
            .burst_size(config.rate_limit_burst.max(1))
            .use_headers()
            .finish()
            .expect("valid governor rate-limit configuration"),
    );

    let cors = build_cors_layer(&config.cors_allowed_origins);

    let rate_limited_api = api_routes(config.enable_swagger)
        .layer(GovernorLayer::new(governor_conf))
        .layer(RequestBodyLimitLayer::new(config.body_limit_bytes));

    Router::new()
        .merge(health_routes())
        .merge(rate_limited_api)
        .layer(ConcurrencyLimitLayer::new(config.max_concurrent_requests))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            header::CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
        .layer(PropagateRequestIdLayer::x_request_id())
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|request: &Request<_>| {
                    let request_id = request
                        .headers()
                        .get("x-request-id")
                        .and_then(|v| v.to_str().ok())
                        .unwrap_or("-");
                    tracing::info_span!(
                        "http_request",
                        method = %request.method(),
                        uri = %request.uri(),
                        request_id = %request_id,
                    )
                })
                .on_response(|response: &Response, latency: Duration, _span: &Span| {
                    tracing::info!(
                        status = %response.status(),
                        latency = ?latency,
                        "response"
                    );
                }),
        )
        .layer(SetRequestIdLayer::x_request_id(MakeRequestUuid))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(config.request_timeout_secs),
        ))
        .layer(cors)
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use sqlx::postgres::PgPoolOptions;
    use tower::ServiceExt;

    fn test_app_with_config(config: AppConfig) -> Router {
        let pool = PgPoolOptions::new()
            .connect_lazy("postgres://user:password@localhost:5432/tasks")
            .expect("lazy pool should construct");
        let state = AppState {
            task_repo: crate::db::tasks::TaskRepository::new(pool),
        };
        build_app(state, &config)
    }

    #[tokio::test]
    async fn sets_security_headers_and_request_id() {
        let app = test_app_with_config(AppConfig::default());

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/")
                    .body(Body::empty())
                    .expect("valid request"),
            )
            .await
            .expect("request should succeed");

        assert_eq!(response.status(), StatusCode::OK);
        let headers = response.headers();
        assert_eq!(headers.get("x-content-type-options").unwrap(), "nosniff");
        assert_eq!(headers.get("x-frame-options").unwrap(), "DENY");
        assert_eq!(headers.get("referrer-policy").unwrap(), "no-referrer");
        assert_eq!(headers.get("cache-control").unwrap(), "no-store");
        assert!(headers.contains_key("x-request-id"));
        assert!(headers.contains_key("x-ratelimit-limit"));
        assert!(headers.contains_key("x-ratelimit-remaining"));
    }

    #[tokio::test]
    async fn rate_limiter_returns_429_when_burst_exceeded_and_exempts_health() {
        let config = AppConfig {
            rate_limit_per_second: 1,
            rate_limit_burst: 2,
            ..AppConfig::default()
        };
        let app = test_app_with_config(config);

        for expected_status in [
            StatusCode::OK,
            StatusCode::OK,
            StatusCode::TOO_MANY_REQUESTS,
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri("/")
                        .header("x-forwarded-for", "203.0.113.10")
                        .body(Body::empty())
                        .expect("valid request"),
                )
                .await
                .expect("request should succeed");
            assert_eq!(response.status(), expected_status);
        }

        // Health probes must remain accessible even when the client IP is rate-limited
        let health_response = app
            .oneshot(
                Request::builder()
                    .uri("/health/live")
                    .header("x-forwarded-for", "203.0.113.10")
                    .body(Body::empty())
                    .expect("valid request"),
            )
            .await
            .expect("health request should succeed");
        assert_eq!(health_response.status(), StatusCode::OK);
    }

    #[tokio::test]
    async fn rejects_oversized_request_body() {
        let config = AppConfig {
            body_limit_bytes: 32,
            ..AppConfig::default()
        };
        let app = test_app_with_config(config);

        let oversized_body = "x".repeat(128);
        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/tasks")
                    .header("content-type", "application/json")
                    .body(Body::from(oversized_body))
                    .expect("valid request"),
            )
            .await
            .expect("request should succeed");

        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }
}
