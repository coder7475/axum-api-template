# Architecture & Codebase Orientation

## Read These First

1. **[`src/main.rs`](../src/main.rs)** — Initializes `tracing` (`pretty` or `json`), loads `.env` via `AppConfig::from_env()`, creates the `PgPool`, runs `sqlx::migrate!`, builds the router via `build_app()`, and runs `axum::serve` with `ConnectInfo<SocketAddr>` and graceful shutdown (`SIGINT`/`SIGTERM`) + `pool.close()`.
2. **[`src/config.rs`](../src/config.rs)** — Centralizes and validates all runtime configuration (`PORT`, `CORS_ALLOWED_ORIGINS`, `RATE_LIMIT_RPS`, `RATE_LIMIT_BURST`, `MAX_CONCURRENT_REQUESTS`, `BODY_LIMIT_BYTES`, `REQUEST_TIMEOUT_SECS`, `DB_*`, `LOG_FORMAT`).
3. **[`src/app.rs`](../src/app.rs)** — Assembles the production middleware stack (`CorsLayer`, `TimeoutLayer`, `SetRequestIdLayer`, `TraceLayer`, `PropagateRequestIdLayer`, security `SetResponseHeaderLayer`s, `RequestBodyLimitLayer`, `ConcurrencyLimitLayer`, `GovernorLayer` per-IP rate limiting).
4. **[`src/routes/tasks.rs`](../src/routes/tasks.rs)** — Mounts all HTTP routes, builds the `ApiDoc` OpenAPI specification, and conditionally serves Swagger UI (`ENABLE_SWAGGER`).
5. **[`src/handlers/tasks.rs`](../src/handlers/tasks.rs)** — Defines `AppState`, input validation (`normalize_title`, `validate_description`, `normalize_pagination`), and all request handlers.

## Request Lifecycle

1. **Middleware & Routing** (`src/app.rs` → `src/routes/tasks.rs`): Incoming requests pass through CORS, request timeout, `x-request-id` assignment/propagation, `TraceLayer` span, security response headers, body size limit, concurrency limit, and per-IP token-bucket rate limiting (`ClientIpKeyExtractor` checks `X-Forwarded-For`, `X-Real-IP`, and `ConnectInfo<SocketAddr>`) before matching a route.
2. **Extraction & Validation** (`src/handlers/tasks.rs` → `src/models/task.rs`): Axum extracts `State<AppState>`, `Path`, `Query`, or `Json<T>`, then handlers normalize and validate inputs.
3. **Persistence** (`src/db/tasks.rs` → `src/db/pool.rs`): Handlers call `TaskRepository` methods, which execute parameterized SQLx queries against `PgPool`.
4. **Response & Error Mapping** (`src/error.rs`): Handlers return `AppResult<T>`. `AppError::into_response` maps errors into consistent JSON responses (`400`, `404`, `500`, or `503`).

## Project Structure

```text
.
├── .github/workflows/ci.yml  # CI pipeline (fmt, clippy, unit & integration tests)
├── Cargo.toml                # Crate manifest, dependencies, and LTO release profile
├── CODE_OF_CONDUCT.md        # Community standards and enforcement
├── CONTRIBUTING.md           # Contribution workflow and quality checks
├── LICENSE                   # MIT License
├── SECURITY.md               # Vulnerability reporting and production security checklist
├── compose.yaml              # Docker Compose for PostgreSQL + API
├── Dockerfile                # Multi-stage non-root production container build
├── .env.example              # Example environment variables
├── docs/                     # Detailed architecture, API, and configuration docs
├── migrations/               # PostgreSQL SQL migrations
├── src/
│   ├── lib.rs                # Public module exports for binary and integration tests
│   ├── main.rs               # Entrypoint, tracing setup, and graceful shutdown
│   ├── app.rs                # Production router & middleware stack (rate limit, CORS, security headers)
│   ├── config.rs             # Environment-based AppConfig with validation and defaults
│   ├── error.rs              # Centralized AppError -> HTTP JSON response mapping
│   ├── db/
│   │   ├── pool.rs           # PgPool configuration (configurable min/max, 5s acquire timeout)
│   │   └── tasks.rs          # TaskRepository SQL queries
│   ├── handlers/
│   │   └── tasks.rs          # Handlers, validation, and AppState
│   ├── models/
│   │   └── task.rs           # Task, TaskStatus, CreateTask, UpdateTask, PaginationQuery
│   └── routes/
│       └── tasks.rs          # Router definitions and OpenAPI spec
└── tests/
    └── api_tests.rs          # PostgreSQL-backed HTTP integration tests
```
