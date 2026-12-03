# Codebase Orientation Map

## 1-Line Summary

`axum-api` is a single-crate Rust REST API service built on Axum, Tokio, SQLx (PostgreSQL), Tower middleware, and `utoipa` OpenAPI documentation, with a `tasks` CRUD domain and health probes.

---

## 5-Minute Explanation

- **Primary tasks in code**:
  - Load and validate environment configuration (`AppConfig::from_env` in `src/config.rs`).
  - Connect to PostgreSQL (`create_pool_with_bounds` in `src/db/pool.rs`) and run embedded SQL migrations (`sqlx::migrate!("./migrations")`).
  - Assemble an Axum `Router` (`build_app` in `src/app.rs`) with rate limiting, concurrency limits, body size limits, timeouts, CORS, security headers, request IDs, and tracing.
  - Serve health probes (`/health`, `/health/live`, `/health/ready`), `tasks` CRUD endpoints (`/tasks`, `/tasks/{id}`), and optional Swagger UI (`/swagger-ui`, `/api-docs/openapi.json`).
- **Primary inputs**:
  - Environment variables (`.env` / process env) read by `AppConfig::from_env`.
  - HTTP requests (`GET`, `POST`, `PATCH`, `DELETE`) with JSON bodies, path UUIDs, and pagination query parameters (`limit`, `offset`).
- **Primary outputs**:
  - JSON HTTP responses (`Task`, `Vec<Task>`, service/health metadata, `ErrorResponse`) and `204 No Content` on delete.
  - Response headers (`x-request-id`, `x-ratelimit-*`, `x-content-type-options`, `x-frame-options`, `referrer-policy`, `cache-control`).
  - PostgreSQL reads/writes on the `tasks` table and structured tracing logs (`pretty` or `json`).
- **Key files (read these first)**:
  1. [`src/main.rs`](../src/main.rs) — Startup sequence, tracing init, pool creation, migrations, `axum::serve`, graceful shutdown.
  2. [`src/app.rs`](../src/app.rs) — Production router assembly (`build_app`) and middleware stack.
  3. [`src/routes/tasks.rs`](../src/routes/tasks.rs) — Route table (`health_routes`, `api_routes`) and `ApiDoc` OpenAPI spec.
  4. [`src/handlers/tasks.rs`](../src/handlers/tasks.rs) — `AppState`, input validation, and HTTP handlers.
  5. [`src/db/tasks.rs`](../src/db/tasks.rs) — `TaskRepository` SQLx queries.
- **Main code paths**:
  - **Startup**: `main()` → `dotenvy::dotenv()` → `AppConfig::from_env()` → `init_tracing()` → `create_pool_with_bounds()` → `sqlx::migrate!("./migrations")` → `AppState` → `build_app()` → `axum::serve(...)`.
  - **HTTP Request**: TCP request → `CorsLayer` → `TimeoutLayer` → `SetRequestIdLayer` → `TraceLayer` → `PropagateRequestIdLayer` → security `SetResponseHeaderLayer`s → `ConcurrencyLimitLayer` → (`GovernorLayer` + `RequestBodyLimitLayer` for `api_routes`) → route handler in `src/handlers/tasks.rs` → `TaskRepository` in `src/db/tasks.rs` → `PgPool` → `AppResult<T>` / `AppError::into_response`.

---

## Deep Dive

- **Type**: Single-crate Rust binary + library (`[package] name = "axum-api"` in `Cargo.toml`, exposing `src/lib.rs` and `src/main.rs`).
- **Primary runtime(s)**: Rust 2024 edition (`rust-version = "1.100.1"`), Tokio async runtime (`tokio` with `full` features), PostgreSQL (`postgres:18.7-alpine` in `compose.yaml`).
- **Entry points**:
  - [`src/main.rs`](../src/main.rs): Binary entry point (`#[tokio::main] async fn main()`). Boots config, tracing, `PgPool`, migrations, `AppState`, `build_app`, and `axum::serve` with `ConnectInfo<SocketAddr>` and `SIGINT`/`SIGTERM` shutdown.
  - [`src/lib.rs`](../src/lib.rs): Library crate root exporting `app`, `config`, `db`, `error`, `handlers`, `models`, and `routes` (used by `src/main.rs` and `tests/api_tests.rs`).
  - [`src/app.rs`](../src/app.rs): `build_app(state: AppState, config: &AppConfig) -> Router` defines the production middleware order and merges `health_routes()` and `api_routes(config.enable_swagger)`.
  - [`src/config.rs`](../src/config.rs): `AppConfig::from_env()` parses and validates all runtime environment variables.

---

## Top-Level Structure

| Path | Purpose | Notes |
| --- | --- | --- |
| `src/` | Application and library source code | Modularized into `app`, `config`, `db`, `error`, `handlers`, `models`, `routes` |
| `migrations/` | PostgreSQL SQLx migrations | Embedded at compile time via `sqlx::migrate!("./migrations")` |
| `tests/` | Integration tests | `tests/api_tests.rs` (marked `#[ignore]`, requires `DATABASE_URL`) |
| `docs/` | Developer onboarding & rustdoc guides | `docs/README.md`, `docs/onboarding.md`, `docs/rustdoc/README.md` |
| `project-docs/` | Reference & workflow documentation | `architecture.md`, `api.md`, `configuration.md`, `development-workflow.md` |
| `.github/workflows/` | CI pipeline | `ci.yml` runs `cargo fmt --check`, `cargo clippy`, `cargo test`, and ignored integration tests |
| `Cargo.toml` / `Cargo.lock` | Crate manifest and lockfile | Sets release LTO/abort profile and `rust`/`clippy` lint levels |
| `compose.yaml` / `Dockerfile` | Container & local DB setup | `db` (`postgres:18.7-alpine`) and multi-stage `api` container |
| `.env.example` | Environment variable template | Copied to `.env` for local runs |

---

## Key Boundaries

- **Presentation / HTTP**:
  - `src/app.rs`: Middleware stack, `ClientIpKeyExtractor` (reads `x-forwarded-for`, `x-real-ip`, `ConnectInfo<SocketAddr>`, or falls back to `127.0.0.1`), `build_cors_layer`.
  - `src/routes/tasks.rs`: `health_routes()`, `api_routes(enable_swagger)`, `task_routes()`, `task_routes_with_swagger(enable_swagger)`, and `ApiDoc` (`#[derive(OpenApi)]`).
  - `src/handlers/tasks.rs`: Request extractors (`State<AppState>`, `Path`, `Query`, `Json`), input validation (`normalize_title`, `validate_description`, `normalize_pagination`), and `#[utoipa::path]` handlers (`root`, `liveness`, `health`, `list_tasks`, `get_task`, `create_task`, `update_task`, `delete_task`).
- **Application / Domain**:
  - `src/models/task.rs`: `TaskStatus` (`Pending`, `InProgress`, `Completed` mapped to PostgreSQL `task_status` enum), `Task`, `CreateTask`, `UpdateTask` (uses `deserialize_double_option` to distinguish omitted `description` from explicit `null`), `PaginationQuery`.
  - `src/handlers/tasks.rs`: `AppState` currently lives here and holds `pub task_repo: TaskRepository`.
- **Persistence / External I/O**:
  - `src/db/pool.rs`: `create_pool` and `create_pool_with_bounds` configure `PgPoolOptions` (`acquire_timeout` 5s, `max_lifetime` 30m, `idle_timeout` 10m).
  - `src/db/tasks.rs`: `TaskRepository` executes parameterized `sqlx::query` / `sqlx::query_as` statements against `PgPool` (`health_check`, `get_all`, `get_by_id`, `create`, `update`, `delete`).
  - `migrations/20261130060752_create_tasks_table.up.sql` / `.down.sql`: Reversible migration defining `task_status` enum, `tasks` table, `idx_tasks_status`, and `idx_tasks_created_at`.
- **Cross-Cutting Concerns**:
  - **Configuration**: `src/config.rs` (`AppConfig`, `ConfigError`, `LogFormat`, `parse_bool_env`).
  - **Errors**: `src/error.rs` (`AppError` -> `IntoResponse` mapping to `400`, `404`, `500`, `503` JSON `ErrorResponse`; `AppResult<T>`).
  - **Observability**: `init_tracing` in `src/main.rs` + `SetRequestIdLayer` / `TraceLayer` / `PropagateRequestIdLayer` in `src/app.rs`.

### Detailed Code Flow: `POST /tasks`

1. Request enters `build_app` router in [`src/app.rs`](../src/app.rs), passing through `CorsLayer`, `TimeoutLayer`, `SetRequestIdLayer`, `TraceLayer`, `PropagateRequestIdLayer`, security `SetResponseHeaderLayer`s, `ConcurrencyLimitLayer`, `GovernorLayer` (per-IP rate limit), and `RequestBodyLimitLayer`.
2. Route `/tasks` (`POST`) in [`src/routes/tasks.rs`](../src/routes/tasks.rs) dispatches to `create_task` in [`src/handlers/tasks.rs`](../src/handlers/tasks.rs).
3. `create_task` extracts `State(state): State<AppState>` and `Json(mut input): Json<CreateTask>`, then validates `input.title` via `normalize_title` (non-empty after trim, max 255 chars) and `input.description` via `validate_description` (max 10,000 chars).
4. `state.task_repo.create(input)` in [`src/db/tasks.rs`](../src/db/tasks.rs) generates `Uuid::new_v4()` and `Utc::now()`, sets `TaskStatus::Pending`, and executes `INSERT INTO tasks ... RETURNING ...` on `PgPool`.
5. On success, `create_task` returns `(StatusCode::CREATED, Json(task))`. On validation or database error, `AppError::into_response` in [`src/error.rs`](../src/error.rs) serializes `{ "error": ..., "status": ... }`.

### Detailed Code Flow: Health Probes

- `GET /health/live` routes via `health_routes()` (outside `GovernorLayer` rate limiting) to `liveness()` in [`src/handlers/tasks.rs`](../src/handlers/tasks.rs), returning `{"status": "ok"}` without touching the database.
- `GET /health` and `GET /health/ready` route via `health_routes()` to `health()`, which calls `state.task_repo.health_check()` (`SELECT 1`). If it fails, `AppError::ServiceUnavailable` returns `503`.

---

## Files Inspected

- `Cargo.toml`, `compose.yaml`, `Dockerfile`, `.env.example`, `.github/workflows/ci.yml`, `CONTRIBUTING.md`, `README.md`
- `migrations/20261130060752_create_tasks_table.up.sql`, `migrations/20261130060752_create_tasks_table.down.sql`
- `src/lib.rs`, `src/main.rs`, `src/app.rs`, `src/config.rs`, `src/error.rs`
- `src/models/mod.rs`, `src/models/task.rs`
- `src/db/mod.rs`, `src/db/pool.rs`, `src/db/tasks.rs`
- `src/handlers/mod.rs`, `src/handlers/tasks.rs`
- `src/routes/mod.rs`, `src/routes/tasks.rs`
- `tests/api_tests.rs`
- `docs/rustdoc/README.md`, `project-docs/architecture.md`, `project-docs/api.md`, `project-docs/configuration.md`

*(Note: `src/app.rs` lines 201–305, `src/config.rs` lines 101–190, `src/handlers/tasks.rs` lines 251–330, and `tests/api_tests.rs` lines 61–93—containing unit/integration tests and config helpers—were not read in full.)*
