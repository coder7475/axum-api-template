# axum-api-template

> A production-ready Rust REST API starter template built with Axum, SQLx, and PostgreSQL—complete with OpenAPI documentation, structured tracing, health probes, and a reference `tasks` CRUD service.

[![CI](https://github.com/coder7475/axum-api-template/actions/workflows/ci.yml/badge.svg)](https://github.com/coder7475/axum-api-template/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-1.85%2B%20(2024)-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

## Why This Exists

Starting a new backend service from scratch means rebuilding the same foundation every time: database pooling, migrations, validation, error serialization, request tracing, health checks, containerization, and CI. `axum-api-template` gives you a clean, modular starting point that compiles to a single binary and lets you focus on your domain from day one.

## Quick Start

**Prerequisites**: [Rust](https://www.rust-lang.org/tools/install) (1.85+ / 2024 edition) and [Docker](https://docs.docker.com/get-docker/) (or a local PostgreSQL 16+ instance).

1. **Create your project from the template**:

   ```bash
   git clone https://github.com/coder7475/axum-api-template.git my-service
   cd my-service
   rm -rf .git && git init
   ```

2. **Configure your environment and start PostgreSQL**:

   ```bash
   cp .env.example .env
   docker compose up -d db
   ```

3. **Run the API** (migrations in `migrations/` run automatically on startup):

   ```bash
   cargo run
   ```

4. **Verify it works**:

   ```bash
   curl -X POST http://localhost:3000/tasks \
     -H "Content-Type: application/json" \
     -d '{"title": "Ship Rust API", "description": "Verify endpoints"}'

   curl http://localhost:3000/tasks
   ```

   Explore the interactive API docs at `http://localhost:3000/swagger-ui`.

## Adapting the Template

1. **Rename the crate**: Update `name` in `Cargo.toml` (currently `axum-api`), and update references in `src/main.rs`, `tests/api_tests.rs`, `.env.example` (`RUST_LOG`), and `Dockerfile`.
2. **Replace or extend the reference domain**: The `tasks` resource (`src/models/task.rs`, `src/db/tasks.rs`, `src/handlers/tasks.rs`, `src/routes/tasks.rs`, and `migrations/20261130060752_create_tasks_table.sql`) is a working reference implementation—use it as a pattern for your own resources or replace it outright.
3. **Harden before production**: Review [SECURITY.md](SECURITY.md) for authentication, CORS origin restrictions, TLS termination, and secrets management.

## 5-Minute Codebase Orientation

### Read These Three Files First

1. **[`src/main.rs`](src/main.rs)** — Initializes `tracing`, loads `.env`, creates the `PgPool`, runs `sqlx::migrate!`, attaches middleware (`SetRequestIdLayer`, `TimeoutLayer`, `TraceLayer`, `CorsLayer`, `PropagateRequestIdLayer`), and runs `axum::serve` with graceful shutdown (`SIGINT`/`SIGTERM`) and `pool.close()`.
2. **[`src/routes/tasks.rs`](src/routes/tasks.rs)** — Mounts all HTTP routes, builds the `ApiDoc` OpenAPI specification, and conditionally serves Swagger UI.
3. **[`src/handlers/tasks.rs`](src/handlers/tasks.rs)** — Defines `AppState`, input validation (`normalize_title`, `validate_description`, `normalize_pagination`), and all request handlers.

### Request Lifecycle

1. **Middleware & Routing** (`src/main.rs` → `src/routes/tasks.rs`): Incoming requests receive an `x-request-id` UUID header, enter a `15s` timeout and `TraceLayer` span, and match a route in `task_routes()`.
2. **Extraction & Validation** (`src/handlers/tasks.rs` → `src/models/task.rs`): Axum extracts `State<AppState>`, `Path`, `Query`, or `Json<T>`, then handlers normalize and validate inputs.
3. **Persistence** (`src/db/tasks.rs` → `src/db/pool.rs`): Handlers call `TaskRepository` methods, which execute parameterized SQLx queries against `PgPool`.
4. **Response & Error Mapping** (`src/error.rs`): Handlers return `AppResult<T>`. `AppError::into_response` maps errors into consistent JSON responses (`400`, `404`, `500`, or `503`).

### Project Structure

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

## Configuration

The server loads environment variables from `.env` at startup via `dotenvy`.

### Application Variables

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `DATABASE_URL` | Yes | — | PostgreSQL connection string (e.g., `postgres://user:password@localhost:5432/tasks`) |
| `PORT` | No | `3000` | TCP port the HTTP server binds to (`0.0.0.0:$PORT`) |
| `RUST_LOG` | No | `axum_api=debug,tower_http=debug` | Tracing filter directives for application and HTTP logs |
| `ENABLE_SWAGGER` | No | `true` | Serves `/swagger-ui` and `/api-docs/openapi.json` unless set to `false`, `0`, or `no` |

### Docker Compose Variables

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `POSTGRES_USER` | No | `user` | PostgreSQL username |
| `POSTGRES_PASSWORD` | No | `password` | PostgreSQL password |
| `POSTGRES_DB` | No | `tasks` | PostgreSQL database name |

## API Reference

All endpoints accept and return `application/json` (except `DELETE /tasks/{id}`, which returns `204 No Content`). Every response includes an `x-request-id` header for request correlation.

- **Swagger UI**: `http://localhost:3000/swagger-ui` (when `ENABLE_SWAGGER` is enabled)
- **OpenAPI JSON**: `http://localhost:3000/api-docs/openapi.json`

### Endpoints

| Method | Path | Description | Success Status |
| --- | --- | --- | --- |
| `GET` | `/` | Service metadata and endpoint list | `200 OK` |
| `GET` | `/health/live` | Liveness probe (process-only, no DB call) | `200 OK` |
| `GET` | `/health`, `/health/ready` | Readiness probe (`SELECT 1` against PostgreSQL) | `200 OK` |
| `GET` | `/tasks` | List paginated tasks, newest first (`?limit=50&offset=0`) | `200 OK` |
| `POST` | `/tasks` | Create a new task | `201 Created` |
| `GET` | `/tasks/{id}` | Fetch a single task by UUID | `200 OK` |
| `PATCH` | `/tasks/{id}` | Partially update a task | `200 OK` |
| `DELETE` | `/tasks/{id}` | Delete a task by UUID | `204 No Content` |

### Task Model & Validation

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "title": "Ship Rust API",
  "description": "Verify endpoints",
  "status": "pending",
  "created_at": "2026-11-30T06:00:00Z",
  "updated_at": "2026-11-30T06:00:00Z"
}
```

- `id`, `status` (defaults to `"pending"`), `created_at`, and `updated_at` are generated server-side on creation.
- `title` is trimmed before persistence and must be `1`–`255` characters.
- `description` is nullable (`string | null`) and at most `10,000` characters.
- `status` accepts `"pending"`, `"inprogress"`, or `"completed"`.
- Pagination (`GET /tasks`): `limit` defaults to `50` (must be `>= 1`, clamped to `100`); `offset` defaults to `0` (must be `>= 0`).

### Request Examples

```bash
# Create a task
curl -X POST http://localhost:3000/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "Write docs", "description": "Add API examples"}'

# List tasks
curl "http://localhost:3000/tasks?limit=20&offset=0"

# Partially update status (omitted fields keep existing values)
curl -X PATCH http://localhost:3000/tasks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{"status": "inprogress"}'

# Clear description explicitly
curl -X PATCH http://localhost:3000/tasks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{"description": null}'

# Delete a task
curl -X DELETE http://localhost:3000/tasks/550e8400-e29b-41d4-a716-446655440000
```

### Error Responses

Application errors return JSON with `error` and `status`:

```json
{
  "error": "Title cannot be empty",
  "status": 400
}
```

| Status | Cause |
| --- | --- |
| `400 Bad Request` | Invalid `title`, `description` over `10,000` characters, or invalid pagination (`limit < 1` or `offset < 0`) |
| `404 Not Found` | No task exists for the provided UUID |
| `408 Request Timeout` | Request exceeded the `15s` server timeout |
| `500 Internal Server Error` | Unexpected database or internal failure (logged via `tracing`, never exposed to clients) |
| `503 Service Unavailable` | Readiness probe failed because PostgreSQL is unreachable |

## Development & Testing

### Optional Local Tools

```bash
cargo install sqlx-cli --no-default-features --features rustls,postgres  # Create migrations
cargo install cargo-watch                                                 # Hot-reload on save
```

Run `cargo watch -x run` for hot-reload during local development, and `sqlx migrate add <name>` to create new migrations in `migrations/`.

### Quality Checks

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Run PostgreSQL-backed integration tests (requires a running PostgreSQL instance and `DATABASE_URL`):

```bash
cargo test -- --ignored
```

## Production Deployment

1. **Configure production secrets in `.env`**:

   ```bash
   cp .env.example .env
   # Set strong POSTGRES_USER / POSTGRES_PASSWORD, ENABLE_SWAGGER=false,
   # and RUST_LOG=info,axum_api=info,tower_http=info
   ```

2. **Build and start the stack**:

   ```bash
   docker compose up -d --build
   ```

   PostgreSQL binds to `127.0.0.1:5432`, `api` waits for `db` to pass its healthcheck before listening on port `3000`, and both containers run with log rotation (`10m` × `3` files).

3. **Operate & terminate TLS**:

   ```bash
   docker compose ps
   docker compose logs -f api
   docker compose down
   ```

   Place a reverse proxy (Nginx, Caddy, or Traefik) in front of port `3000` to terminate TLS, and restrict `CorsLayer` origins in `src/main.rs` before serving untrusted browser traffic.

## Contributing

Contributions are welcome! See [CONTRIBUTING.md](CONTRIBUTING.md) for the workflow and required checks, and follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Security

Do not report security vulnerabilities in public issues. Follow the private disclosure process and production hardening checklist in [SECURITY.md](SECURITY.md).

## License

[MIT License](LICENSE) © 2026 coder7475
