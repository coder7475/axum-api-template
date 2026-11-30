# Architecture & Codebase Orientation

## Read These Three Files First

1. **[`src/main.rs`](../src/main.rs)** — Initializes `tracing`, loads `.env`, creates the `PgPool`, runs `sqlx::migrate!`, attaches middleware (`SetRequestIdLayer`, `TimeoutLayer`, `TraceLayer`, `CorsLayer`, `PropagateRequestIdLayer`), and runs `axum::serve` with graceful shutdown (`SIGINT`/`SIGTERM`) and `pool.close()`.
2. **[`src/routes/tasks.rs`](../src/routes/tasks.rs)** — Mounts all HTTP routes, builds the `ApiDoc` OpenAPI specification, and conditionally serves Swagger UI (`ENABLE_SWAGGER`).
3. **[`src/handlers/tasks.rs`](../src/handlers/tasks.rs)** — Defines `AppState`, input validation (`normalize_title`, `validate_description`, `normalize_pagination`), and all request handlers.

## Request Lifecycle

1. **Middleware & Routing** (`src/main.rs` → `src/routes/tasks.rs`): Incoming requests receive an `x-request-id` UUID header, enter a `15s` timeout and `TraceLayer` span, and match a route in `task_routes()`.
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
│   ├── main.rs               # Entrypoint, middleware stack, and graceful shutdown
│   ├── error.rs              # Centralized AppError -> HTTP JSON response mapping
│   ├── db/
│   │   ├── pool.rs           # PgPool configuration (min 2, max 10, 5s acquire timeout)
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
