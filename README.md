# axum-api-template

> A production-ready starter backend template for building REST APIs with Rust, Axum, SQLx, and PostgreSQL. Includes a complete reference CRUD resource (`tasks`) you can adapt or replace for your own domain.

## Why This Exists

Starting a new backend service from scratch means wiring up the same foundational pieces every time: type-safe SQL queries, automatic schema migrations, interactive OpenAPI documentation, structured request tracing, consistent JSON error handling, containerization, and integration tests. `axum-api-template` gives you a clean, modular starting point that compiles to a single binary and runs with minimal memory overhead.

## Using This Template

1. **Create your repository** using the **"Use this template"** button on GitHub (or clone it directly):

   ```bash
   git clone https://github.com/coder7475/axum-api-template.git my-service
   cd my-service
   rm -rf .git && git init
   ```

2. **Rename the crate** for your service:
   - Update `name` in `Cargo.toml` (currently `axum-api`).
   - Update the crate name in `src/main.rs`, `tests/api_tests.rs`, `.env.example` (`RUST_LOG`), and `Dockerfile` if you rename the binary/library.

3. **Replace or extend the example domain**:
   - The `tasks` module (`src/models/task.rs`, `src/db/tasks.rs`, `src/handlers/tasks.rs`, `src/routes/tasks.rs`, and `migrations/20261130060752_create_tasks_table.sql`) is a working reference implementation. Keep it as a guide while adding your own resources, or swap it out for your domain models and migrations.

## Quick Start

**Prerequisites**: [Rust](https://www.rust-lang.org/tools/install) (2024 edition / 1.85+) and [Docker](https://docs.docker.com/get-docker/) (or a local PostgreSQL 16+ instance).

1. **Configure your environment**:

   ```bash
   cp .env.example .env
   ```

2. **Start PostgreSQL**:

   ```bash
   docker compose up -d db
   ```

   *(If you use a local PostgreSQL instance instead, update `DATABASE_URL` in `.env` to point to it.)*

3. **Start the server** (migrations in `migrations/` run automatically on startup):

   ```bash
   cargo run
   ```

4. **Create and fetch a task**:

   ```bash
   curl -X POST http://localhost:3000/tasks \
     -H "Content-Type: application/json" \
     -d '{"title": "Ship Rust API", "description": "Verify endpoints"}'

   curl http://localhost:3000/tasks
   ```

   You can also explore and test every endpoint in Swagger UI at `http://localhost:3000/swagger-ui`.

## 5-Minute Codebase Orientation

### If You Only Read Three Files First

1. **[`src/main.rs`](src/main.rs)** — Boots tracing, loads `.env` via `dotenvy::dotenv()`, creates the `PgPool` via `create_pool`, runs `sqlx::migrate!("./migrations")`, wires `AppState` and `TraceLayer::new_for_http()`, and starts `axum::serve` with `shutdown_signal()` on `0.0.0.0:$PORT`.
2. **[`src/routes/tasks.rs`](src/routes/tasks.rs)** — Defines `task_routes()` (all HTTP routes plus `SwaggerUi` at `/swagger-ui` and `/api-docs/openapi.json`) and `ApiDoc` (`utoipa::OpenApi`).
3. **[`src/handlers/tasks.rs`](src/handlers/tasks.rs)** — Defines `AppState`, input validation (`validate_title`, `normalize_pagination`), and all HTTP handlers (`root`, `health`, `list_tasks`, `get_task`, `create_task`, `update_task`, `delete_task`).

### How a Request Moves Through the Code

1. **Router (`src/routes/tasks.rs`)**: `task_routes()` matches the HTTP method and path (for example, `POST /tasks` -> `create_task`) and wraps requests in `TraceLayer` (`src/main.rs`).
2. **Handler & Validation (`src/handlers/tasks.rs`)**: Axum extracts `State(state): State<AppState>`, `Path`, `Query`, or `Json<T>` into structs from `src/models/task.rs`, then runs handler validation (such as `validate_title` or `normalize_pagination`).
3. **Repository & SQL (`src/db/tasks.rs`)**: The handler calls `state.task_repo.<method>(...)` on `TaskRepository`, which executes parameterized `sqlx::query` / `sqlx::query_as::<_, Task>` statements against `PgPool` (`src/db/pool.rs`).
4. **Response or Error (`src/error.rs`)**: Handlers return `AppResult<T>` (`Result<T, AppError>`). `AppError::into_response` maps `NotFound` (`404`), `BadRequest` (`400`), `Database` (`500`), and `Internal` (`500`) into `{"error": "...", "status": <code>}` JSON responses.

### Module Ownership Map

| Layer | File | Owns |
| --- | --- | --- |
| Entrypoint | [`src/main.rs`](src/main.rs) | Tracing init, `.env` loading, DB pool/migrations startup, `TraceLayer`, graceful shutdown (`SIGINT`/`SIGTERM`) |
| Crate Exports | [`src/lib.rs`](src/lib.rs) | Exposes `db`, `error`, `handlers`, `models`, `routes` for `main.rs` and `tests/api_tests.rs` |
| Routing & OpenAPI | [`src/routes/tasks.rs`](src/routes/tasks.rs) | `task_routes()` router, `ApiDoc` OpenAPI spec, Swagger UI mount |
| HTTP Handlers | [`src/handlers/tasks.rs`](src/handlers/tasks.rs) | `AppState`, request extraction, `validate_title`, `normalize_pagination`, `#[utoipa::path]` handlers |
| Domain Models | [`src/models/task.rs`](src/models/task.rs) | `Task`, `TaskStatus`, `CreateTask`, `UpdateTask` (distinguishes omitted vs `null` `description`), `PaginationQuery` |
| Persistence | [`src/db/pool.rs`](src/db/pool.rs), [`src/db/tasks.rs`](src/db/tasks.rs) | `create_pool()` (`max_connections(10)`, `min_connections(2)`), `TaskRepository` SQL queries |
| Error Mapping | [`src/error.rs`](src/error.rs) | `AppError`, `AppResult<T>`, `ErrorResponse`, `IntoResponse` implementation |
| Integration Tests | [`tests/api_tests.rs`](tests/api_tests.rs) | `setup_test_app()` and `#[ignore]` PostgreSQL-backed HTTP tests via `tower::ServiceExt::oneshot` |

## Prerequisites & Tooling

### Required

1. **Rust toolchain (2024 edition / Rust 1.85+)** — provides `rustc`, `cargo`, `rustfmt`, and `clippy`:

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   rustup component add rustfmt clippy
   ```

2. **Docker & Docker Compose** — runs PostgreSQL locally and builds the production container:
   - **Linux**: Install [Docker Engine and the Compose plugin](https://docs.docker.com/engine/install/)
   - **macOS / Windows**: Install [Docker Desktop](https://www.docker.com/products/docker-desktop/)

   *(Alternatively, install PostgreSQL 16+ directly on your machine and set `DATABASE_URL` in `.env`.)*

### Optional Development Tools

- **`sqlx-cli`** — creates new SQL migration files in `migrations/`:

  ```bash
  cargo install sqlx-cli --no-default-features --features rustls,postgres
  ```

- **`cargo-watch`** — rebuilds and restarts the API automatically when you edit source files:

  ```bash
  cargo install cargo-watch
  ```

- **`curl`** — used in the examples below to test endpoints (pre-installed on macOS and most Linux distributions; on Debian/Ubuntu, install with `sudo apt install curl`).

## Configuration

The server loads environment variables from `.env` at startup via `dotenvy`.

### Application Variables

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `DATABASE_URL` | Yes | — | PostgreSQL connection string (e.g. `postgres://user:password@localhost:5432/tasks`) |
| `RUST_LOG` | No | `axum_api=debug,tower_http=debug` | Tracing filter directives for application and HTTP logs |
| `PORT` | No | `3000` | TCP port the HTTP server binds to (`0.0.0.0:$PORT`) |

### Docker Compose Variables

`compose.yaml` reads these variables from `.env` when starting the `db` and `api` containers:

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `POSTGRES_USER` | No | `user` | PostgreSQL username |
| `POSTGRES_PASSWORD` | No | `password` | PostgreSQL password |
| `POSTGRES_DB` | No | `tasks` | PostgreSQL database name |

## API Reference

All endpoints accept and return `application/json` (except `DELETE /tasks/{id}`, which returns an empty `204 No Content` body).

Interactive API documentation is served at:
- **Swagger UI**: `http://localhost:3000/swagger-ui`
- **OpenAPI JSON**: `http://localhost:3000/api-docs/openapi.json`

### Endpoints

| Method | Path | Description | Success Status |
|--------|------|-------------|----------------|
| `GET` | `/` | Service metadata and available endpoints | `200 OK` |
| `GET` | `/health` | Readiness check (`SELECT 1` against PostgreSQL) | `200 OK` |
| `GET` | `/tasks` | List paginated tasks, newest first (`?limit=50&offset=0`) | `200 OK` |
| `POST` | `/tasks` | Create a new task | `201 Created` |
| `GET` | `/tasks/{id}` | Fetch a single task by UUID | `200 OK` |
| `PATCH` | `/tasks/{id}` | Partially update a task | `200 OK` |
| `DELETE` | `/tasks/{id}` | Delete a task by UUID | `204 No Content` |

### Pagination (`GET /tasks`)

| Query Parameter | Type | Default | Constraints |
|-----------------|------|---------|-------------|
| `limit` | integer | `50` | Must be `>= 1`; values above `100` are clamped to `100` |
| `offset` | integer | `0` | Must be `>= 0` |

### Task Model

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
- `title` must be non-empty after trimming whitespace and at most `255` characters.
- `description` is nullable (`string | null`).
- Valid `status` values are `"pending"`, `"inprogress"`, and `"completed"`.

### Examples

**Create a task** (`POST /tasks`):

```bash
curl -X POST http://localhost:3000/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "Write docs", "description": "Add API examples"}'
```

**List tasks with pagination** (`GET /tasks`):

```bash
curl "http://localhost:3000/tasks?limit=20&offset=0"
```

**Partially update a task** (`PATCH /tasks/{id}`):

Omitted fields keep their current values. To clear `description`, pass `"description": null` explicitly.

```bash
# Update status only
curl -X PATCH http://localhost:3000/tasks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{"status": "inprogress"}'

# Clear description
curl -X PATCH http://localhost:3000/tasks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{"description": null}'
```

**Delete a task** (`DELETE /tasks/{id}`):

```bash
curl -X DELETE http://localhost:3000/tasks/550e8400-e29b-41d4-a716-446655440000
```

### Error Responses

Errors return a JSON object with `error` and `status` fields:

```json
{
  "error": "Title cannot be empty",
  "status": 400
}
```

| Status | Cause |
|--------|-------|
| `400 Bad Request` | Empty/whitespace-only `title`, `title` over `255` characters, or invalid pagination (`limit < 1` or `offset < 0`) |
| `404 Not Found` | No task exists for the provided UUID |
| `500 Internal Server Error` | Unexpected database or internal failure (details are logged via `tracing`, not exposed to clients) |

## Database Migrations

Migrations live in `migrations/` and run automatically when the server starts via `sqlx::migrate!("./migrations")`.

To create a new migration with `sqlx-cli`:

```bash
# Install sqlx-cli if you haven't already
cargo install sqlx-cli --no-default-features --features rustls,postgres

# Add a new migration file
sqlx migrate add <migration_name>
```

## Project Structure

```text
.
├── Cargo.toml             # Crate manifest, dependencies, and LTO release profile
├── CODE_OF_CONDUCT.md     # Community standards and enforcement
├── CONTRIBUTING.md        # Contribution workflow and quality checks
├── LICENSE                # MIT License
├── SECURITY.md            # Vulnerability reporting and production security checklist
├── compose.yaml           # Docker Compose for PostgreSQL + API
├── Dockerfile             # Multi-stage production container build
├── .env.example           # Example environment variables
├── migrations/            # PostgreSQL SQL migrations
├── src/
│   ├── lib.rs             # Crate module exports
│   ├── main.rs            # Server entrypoint, tracing, and graceful shutdown
│   ├── error.rs           # Centralized AppError -> HTTP response mapping
│   ├── db/
│   │   ├── pool.rs        # PostgreSQL connection pool configuration
│   │   └── tasks.rs       # Example TaskRepository queries
│   ├── handlers/
│   │   └── tasks.rs       # Example Axum request handlers, validation, and AppState
│   ├── models/
│   │   └── task.rs        # Example Task, TaskStatus, CreateTask, UpdateTask, PaginationQuery
│   └── routes/
│       └── tasks.rs       # Router definitions and OpenAPI spec
└── tests/
    └── api_tests.rs       # HTTP integration tests
```

## Local Development

Run PostgreSQL in Docker and run the Rust API on your host for fast incremental builds and hot-reload:

1. **Start only the database**:

   ```bash
   docker compose up -d db
   ```

2. **Configure `.env`**:

   ```bash
   cp .env.example .env
   ```

3. **Run with hot-reload** (requires `cargo-watch`, or use `cargo run`):

   ```bash
   cargo watch -x run
   ```

   The server applies pending files in `migrations/` on startup and listens on `http://localhost:3000`.

4. **Extend the API**:
   - **Schema**: `sqlx migrate add <migration_name>`
   - **Models**: `src/models/task.rs`
   - **Queries**: `src/db/tasks.rs`
   - **Handlers**: `src/handlers/tasks.rs`
   - **Routes & OpenAPI**: `src/routes/tasks.rs`
   - **Errors**: `src/error.rs`

## Testing & Code Quality

Run formatting checks, Clippy lints, and unit tests:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Run PostgreSQL-backed integration tests (requires a running PostgreSQL instance and `DATABASE_URL`):

```bash
cargo test -- --ignored
```

## Production Deployment (Docker Compose)

Run PostgreSQL and the production API container (compiled with LTO in `[profile.release]`) with Docker Compose:

1. **Create `.env` with strong production credentials**:

   ```bash
   cp .env.example .env
   # Set strong POSTGRES_USER / POSTGRES_PASSWORD and RUST_LOG=info,axum_api=info,tower_http=info
   ```

2. **Build and start in detached mode**:

   ```bash
   docker compose up -d --build
   ```

   PostgreSQL binds to `127.0.0.1:5432` (not exposed publicly), both services use `restart: unless-stopped` with log rotation (`10m` × `3` files), and `api` waits for `db` to pass its healthcheck before starting on port `3000`.

3. **Operate the stack**:

   ```bash
   docker compose ps            # check container health
   docker compose logs -f api   # tail API logs
   docker compose down          # stop services (keeps postgres_data volume)
   ```

4. **Terminate TLS**: Place a reverse proxy (such as Nginx, Caddy, or Traefik) in front of `localhost:3000` to handle HTTPS and external traffic.

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for the development setup, commit conventions, and required checks (`cargo fmt`, `cargo clippy`, `cargo test`), and adhere to our [Code of Conduct](CODE_OF_CONDUCT.md).

## Security

If you discover a security vulnerability, please follow the private disclosure instructions in [SECURITY.md](SECURITY.md) rather than opening a public issue. `SECURITY.md` also includes a production hardening checklist for projects generated from this template.

## License

This project is licensed under the [MIT License](LICENSE).
