# axum-api

> A production-ready REST API template for managing tasks, built with Rust, Axum, SQLx, and PostgreSQL.

## Why This Exists

Building a reliable backend API requires more than routing HTTP requests—you need type-safe SQL queries, automatic schema migrations, interactive OpenAPI documentation, structured request tracing, and consistent JSON error handling. `axum-api` gives you a clean, modular starting point that compiles to a single binary and runs with minimal memory overhead.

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
├── Cargo.toml           # Dependencies and LTO release profile
├── compose.yaml         # Docker Compose for PostgreSQL + API
├── Dockerfile           # Multi-stage production container build
├── .env.example         # Example environment variables
├── migrations/          # PostgreSQL SQL migrations
├── src/
│   ├── lib.rs           # Crate module exports
│   ├── main.rs          # Server entrypoint, tracing, and graceful shutdown
│   ├── error.rs         # Centralized AppError -> HTTP response mapping
│   ├── db/
│   │   ├── pool.rs      # PostgreSQL connection pool configuration
│   │   └── tasks.rs     # TaskRepository queries
│   ├── handlers/
│   │   └── tasks.rs     # Axum request handlers, validation, and AppState
│   ├── models/
│   │   └── task.rs      # Task, TaskStatus, CreateTask, UpdateTask, PaginationQuery
│   └── routes/
│       └── tasks.rs     # Router definitions and OpenAPI spec
└── tests/
    └── api_tests.rs     # HTTP integration tests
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
