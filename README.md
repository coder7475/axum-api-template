# axum-api

> A production-ready REST API for managing tasks, built with Rust, Axum, SQLx, and PostgreSQL.

## Why This Exists

Building a reliable backend API requires more than routing HTTP requests—you need type-safe database queries, automatic schema migrations, structured request tracing, and consistent JSON error handling. `axum-api` gives you a clean, modular starting point that compiles to a single binary and runs with minimal memory overhead.

## Quick Start

**Prerequisites**: [Rust](https://www.rust-lang.org/tools/install) (2024 edition) and a running PostgreSQL instance.

1. **Configure your environment**:

   ```bash
   cp .env.example .env
   # Update DATABASE_URL in .env to point to your PostgreSQL database
   ```

2. **Start the server** (migrations run automatically on startup):

   ```bash
   cargo run
   ```

3. **Create and fetch a task**:

   ```bash
   curl -X POST http://localhost:3000/tasks \
     -H "Content-Type: application/json" \
     -d '{"title": "Ship Rust API", "description": "Verify endpoints"}'

   curl http://localhost:3000/tasks
   ```

## Configuration

The application loads environment variables from `.env` at startup via `dotenvy`.

| Variable | Required | Default | Description |
|----------|----------|---------|-------------|
| `DATABASE_URL` | Yes | — | PostgreSQL connection string (e.g. `postgres://user:password@localhost:5432/tasks`) |
| `RUST_LOG` | No | `axum_api=debug,tower_http=debug` | Tracing filter directives for application and HTTP logs |

The HTTP server listens on `0.0.0.0:3000`.

## API Reference

All endpoints accept and return `application/json`.

Interactive API documentation is served at:
- **Swagger UI**: `http://localhost:3000/swagger-ui`
- **OpenAPI JSON**: `http://localhost:3000/api-docs/openapi.json`

### Endpoints

| Method | Path | Description | Success Status |
|--------|------|-------------|----------------|
| `GET` | `/` | Service metadata & endpoints | `200 OK` |
| `GET` | `/tasks` | List all tasks (newest first) | `200 OK` |
| `POST` | `/tasks` | Create a new task | `201 Created` |
| `GET` | `/tasks/{id}` | Fetch a single task by UUID | `200 OK` |
| `PATCH` | `/tasks/{id}` | Partially update a task | `200 OK` |
| `DELETE` | `/tasks/{id}` | Delete a task by UUID | `204 No Content` |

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

Valid `status` values are `"pending"`, `"inprogress"`, and `"completed"`.

### Examples

**Create a task** (`POST /tasks`):

```bash
curl -X POST http://localhost:3000/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "Write docs", "description": "Add API examples"}'
```

**Update a task** (`PATCH /tasks/{id}`):

```bash
curl -X PATCH http://localhost:3000/tasks/550e8400-e29b-41d4-a716-446655440000 \
  -H "Content-Type: application/json" \
  -d '{"status": "inprogress"}'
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

- `400 Bad Request`: Empty or whitespace-only `title` on `POST` or `PATCH`.
- `404 Not Found`: No task exists for the provided UUID.
- `500 Internal Server Error`: Unexpected database or internal failure (details are logged via `tracing`, not exposed to clients).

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
│   ├── main.rs          # Server entrypoint, tracing, and middleware
│   ├── error.rs         # Centralized AppError -> HTTP response mapping
│   ├── db/
│   │   ├── pool.rs      # PostgreSQL connection pool configuration
│   │   └── tasks.rs     # TaskRepository queries
│   ├── handlers/
│   │   └── tasks.rs     # Axum request handlers and AppState
│   ├── models/
│   │   └── task.rs      # Task, TaskStatus, CreateTask, UpdateTask
│   └── routes/
│       └── tasks.rs     # Router definitions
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
   cargo install cargo-watch # if not already installed
   cargo watch -x run
   ```

   The server applies pending files in `migrations/` on startup and listens on `http://localhost:3000`.

4. **Make changes**:
   - **Schema**: `sqlx migrate add <migration_name>`
   - **Models**: `src/models/task.rs`
   - **Queries**: `src/db/tasks.rs`
   - **Handlers**: `src/handlers/tasks.rs`
   - **Routes**: `src/routes/tasks.rs`
   - **Errors**: `src/error.rs`

## Testing & Code Quality

Run unit tests, formatting checks, and Clippy lints:

```bash
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Run PostgreSQL-backed integration tests (requires `DATABASE_URL` to be set):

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

   PostgreSQL is bound to `127.0.0.1:5432` (not exposed publicly), both services use `restart: unless-stopped` with log rotation (`10m` × `3` files), and `api` waits for `db` to pass its healthcheck before starting on port `3000`.

3. **Operate the stack**:

   ```bash
   docker compose ps            # check container health
   docker compose logs -f api   # tail API logs
   docker compose down          # stop services (keeps postgres_data volume)
   ```

4. **Terminate TLS**: Place a reverse proxy (such as Nginx, Caddy, or Traefik) in front of `localhost:3000` to handle HTTPS and external traffic.
