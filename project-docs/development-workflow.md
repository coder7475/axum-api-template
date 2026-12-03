# Development Workflow Guide

After completing this guide, you will know how to create and run SQLx database migrations, seed local PostgreSQL data, add a new domain module from database table to OpenAPI-documented HTTP routes, and verify your changes against the repository's CI checks.

---

## Prerequisites

Before you start, ensure you have:

- **Rust `1.100.1+`** (2024 edition) with `rustfmt` and `clippy`
- **Docker & Docker Compose** (or a local **PostgreSQL 18.7+** instance)
- **`sqlx-cli`** (for creating, inspecting, and reverting migrations):

  ```bash
  cargo install sqlx-cli --no-default-features --features rustls,postgres
  ```

- **`cargo-watch`** (optional, for hot-reloading during local development):

  ```bash
  cargo install cargo-watch
  ```

Ensure your `.env` file exists and PostgreSQL is running:

```bash
cp .env.example .env
docker compose up -d db
```

---

## 1. Database Migrations

This template uses **SQLx** (`sqlx::migrate!`) with PostgreSQL. Migrations live in [`migrations/`](../migrations/).

### How Migrations Run

When the server starts in [`src/main.rs`](../src/main.rs), it executes:

```rust
sqlx::migrate!("./migrations").run(&pool).await?;
```

Integration tests in [`tests/api_tests.rs`](../tests/api_tests.rs) run the same macro before executing requests. Because `sqlx::migrate!` embeds the SQL files into the compiled binary at build time, your application automatically applies any pending migrations on startup—both locally and inside the Docker image.

> **Tip**: If you add or edit a `.sql` migration file without modifying any `.rs` file, Cargo's incremental build may not re-run the `sqlx::migrate!` macro. Force a recompile with `touch src/main.rs` before running `cargo build` or `cargo run`.

### Create a New Migration

Use `sqlx-cli` to generate a timestamped SQL file in `migrations/`:

```bash
# Standard forward-only migration
sqlx migrate add create_notes_table

# Reversible migration (creates both .up.sql and .down.sql)
sqlx migrate add -r create_notes_table
```

Follow the PostgreSQL conventions established in [`20261130060752_create_tasks_table.up.sql`](../migrations/20261130060752_create_tasks_table.up.sql):

- Use `UUID PRIMARY KEY` for entity IDs (generated server-side via `Uuid::new_v4()`).
- Use `TIMESTAMPTZ NOT NULL DEFAULT NOW()` for `created_at` and `updated_at`.
- Add explicit `CREATE INDEX` statements for columns used in `WHERE` or `ORDER BY` clauses.

Example (`migrations/<timestamp>_create_notes_table.sql`):

```sql
CREATE TABLE notes (
    id UUID PRIMARY KEY,
    title VARCHAR(255) NOT NULL,
    body TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_notes_created_at ON notes(created_at DESC);
```

### Run, Inspect, and Revert Migrations

Make sure `DATABASE_URL` is exported (or present in `.env`, which `sqlx-cli` reads automatically):

```bash
# Check which migrations are pending or applied
sqlx migrate info

# Apply all pending migrations manually
sqlx migrate run

# Revert the last reversible (.down.sql) migration
sqlx migrate revert
```

### Resetting Your Local Database

If you need a clean slate during local development:

```bash
docker compose down -v
docker compose up -d db
cargo run
```

> **Warning**: `docker compose down -v` deletes the `postgres_data` volume and destroys all local database data. Never run this against a shared or production environment.

---

## 2. Database Seeding

This template does not include a dedicated seed runner or `seeds/` directory by default, keeping the starter minimal. Depending on your workflow, use one of the two patterns below.

> **Important**: Keep development/test seed data out of `migrations/`. Migrations run automatically in production on every startup, whereas seeds are typically for local development, staging, or integration fixtures.

### Option A: Idempotent SQL Seed Script (Recommended for Quick Local Setup)

Create a `seeds/` directory with idempotent SQL (`ON CONFLICT DO NOTHING` or `WHERE NOT EXISTS`) so you can run it safely multiple times:

```sql
-- seeds/dev_seed.sql
INSERT INTO tasks (id, title, description, status, created_at, updated_at)
VALUES
    ('11111111-1111-1111-1111-111111111111', 'Review API docs', 'Verify OpenAPI schemas in /swagger-ui', 'pending', NOW(), NOW()),
    ('22222222-2222-2222-2222-222222222222', 'Configure production env', 'Set LOG_FORMAT=json and CORS_ALLOWED_ORIGINS', 'inprogress', NOW(), NOW()),
    ('33333333-3333-3333-3333-333333333333', 'Run integration suite', 'Execute cargo test -- --ignored', 'completed', NOW(), NOW())
ON CONFLICT (id) DO NOTHING;
```

Apply the seed file through the running Docker Compose `db` container (no local `psql` installation required):

```bash
docker compose exec -T db psql -U user -d tasks < seeds/dev_seed.sql
```

If you changed `POSTGRES_USER` or `POSTGRES_DB` in `.env`, pass those values instead of `user` and `tasks`. If you have `psql` installed locally, you can also run:

```bash
psql "$DATABASE_URL" -f seeds/dev_seed.sql
```

### Option B: Rust Seed Binary (`src/bin/seed.rs`)

If your seed logic needs programmatic data generation, password hashing, or reuse of repository methods (such as [`TaskRepository`](../src/db/tasks.rs)), add a second binary target in `src/bin/seed.rs`:

```rust
// src/bin/seed.rs
use axum_api::config::AppConfig;
use axum_api::db::pool::create_pool_with_bounds;
use axum_api::db::tasks::TaskRepository;
use axum_api::models::task::CreateTask;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let config = AppConfig::from_env()?;

    let pool = create_pool_with_bounds(
        &config.database_url,
        config.db_min_connections,
        config.db_max_connections,
    )
    .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    let repo = TaskRepository::new(pool.clone());
    if repo.get_all(1, 0).await?.is_empty() {
        repo.create(CreateTask {
            title: "Sample task".to_string(),
            description: Some("Seeded via src/bin/seed.rs".to_string()),
        })
        .await?;
        println!("Seeded initial task.");
    } else {
        println!("Database already contains tasks; skipping seed.");
    }

    pool.close().await;
    Ok(())
}
```

Run it with:

```bash
cargo run --bin seed
```

---

## 3. Creating a New Module (End-to-End)

The codebase separates each domain into four layers plus migration, wiring, and tests:

```text
migrations/<timestamp>_create_<resource>.sql   # 1. PostgreSQL schema
src/models/<resource>.rs                       # 2. Domain structs, DTOs, utoipa schemas
src/db/<resource>.rs                           # 3. Repository & SQLx queries
src/handlers/<resource>.rs                     # 4. Axum handlers, validation & utoipa paths
src/routes/<resource>.rs                       # 5. Router & OpenAPI registration
src/main.rs + src/app.rs                       # 6. AppState & router wiring
tests/api_tests.rs                             # 7. Integration tests
```

Follow these steps to add a new `notes` module alongside `tasks`.

### Step 1: Add the Database Migration

Create `migrations/<timestamp>_create_notes_table.sql` using `sqlx migrate add create_notes_table` as shown in [Database Migrations](#1-database-migrations).

### Step 2: Define Models and DTOs

Create `src/models/note.rs` following [`src/models/task.rs`](../src/models/task.rs):

- Derive `FromRow` on the database-backed struct (`Note`).
- Derive `Serialize`, `Deserialize`, and `ToSchema` (from `utoipa`) so the struct appears in OpenAPI / Swagger UI.
- Keep creation (`CreateNote`) and partial update (`UpdateNote`) DTOs separate from the stored model.
- Add unit tests for serialization/deserialization in a `#[cfg(test)] mod tests` block.

Export the module in [`src/models/mod.rs`](../src/models/mod.rs):

```rust
pub mod note;
pub mod task;
```

### Step 3: Implement the Repository

Create `src/db/notes.rs` following [`src/db/tasks.rs`](../src/db/tasks.rs):

- Define `#[derive(Clone)] pub struct NoteRepository { pool: PgPool }` with `pub fn new(pool: PgPool) -> Self`.
- Return `AppResult<T>` (from [`src/error.rs`](../src/error.rs)) on all methods.
- Map missing records to `AppError::NotFound(...)` using `.fetch_optional(&self.pool).await?.ok_or_else(...)`.
- Use parameterized queries (`$1`, `$2`, ...) via `sqlx::query_as` or `sqlx::query`.

Export the module in [`src/db/mod.rs`](../src/db/mod.rs):

```rust
pub mod notes;
pub mod pool;
pub mod tasks;
```

### Step 4: Add Handlers and Update `AppState`

Create `src/handlers/notes.rs` following [`src/handlers/tasks.rs`](../src/handlers/tasks.rs):

- Validate and normalize incoming payloads (returning `AppError::BadRequest(...)` on invalid input).
- Annotate each handler with `#[utoipa::path(...)]` so it can be registered in `ApiDoc`.
- Return `AppResult<(StatusCode, Json<Note>)>` for `POST`, `AppResult<Json<...>>` for `GET`/`PATCH`, and `AppResult<StatusCode>` (`StatusCode::NO_CONTENT`) for `DELETE`.

Export the module in [`src/handlers/mod.rs`](../src/handlers/mod.rs):

```rust
pub mod notes;
pub mod tasks;
```

Add `note_repo: NoteRepository` to `AppState` (currently defined in [`src/handlers/tasks.rs`](../src/handlers/tasks.rs)):

```rust
#[derive(Clone)]
pub struct AppState {
    pub task_repo: TaskRepository,
    pub note_repo: NoteRepository,
}
```

> **Tip**: As you add more modules, consider moving `AppState` into `src/handlers/mod.rs` or a dedicated `src/state.rs` module so handlers do not depend on `handlers::tasks::AppState`.

### Step 5: Define Routes and Register OpenAPI Docs

Create `src/routes/notes.rs` following [`src/routes/tasks.rs`](../src/routes/tasks.rs):

```rust
use axum::{Router, routing::{delete, get, patch, post}};
use crate::handlers::notes::{create_note, delete_note, get_note, list_notes, update_note};
use crate::handlers::tasks::AppState;

pub fn note_routes() -> Router<AppState> {
    Router::new()
        .route("/notes", get(list_notes).post(create_note))
        .route("/notes/{id}", get(get_note).patch(update_note).delete(delete_note))
}
```

Export it in [`src/routes/mod.rs`](../src/routes/mod.rs):

```rust
pub mod notes;
pub mod tasks;
```

Then wire it into the application:

1. In [`src/routes/tasks.rs`](../src/routes/tasks.rs), merge `crate::routes::notes::note_routes()` inside `api_routes(enable_swagger)` (or merge it into `rate_limited_api` inside [`src/app.rs`](../src/app.rs) so it inherits `GovernorLayer` and `RequestBodyLimitLayer`).
2. Add the new handler paths, component schemas (`Note`, `CreateNote`, `UpdateNote`), and tag (`(name = "notes", description = "Note management endpoints")`) to `#[derive(OpenApi)]` on `ApiDoc` in [`src/routes/tasks.rs`](../src/routes/tasks.rs).
3. Update the `endpoints` list in `root()` ([`src/handlers/tasks.rs`](../src/handlers/tasks.rs)) if you want the new routes advertised at `GET /`.

### Step 6: Wire `AppState` in `main.rs` and Tests

Update `AppState` initialization in [`src/main.rs`](../src/main.rs):

```rust
let state = AppState {
    task_repo: TaskRepository::new(pool.clone()),
    note_repo: NoteRepository::new(pool.clone()),
};
```

Update `setup_test_app()` in [`tests/api_tests.rs`](../tests/api_tests.rs) (and any router tests in [`src/app.rs`](../src/app.rs)) with the new repository field, then add integration tests marked `#[ignore = "requires a running PostgreSQL instance and DATABASE_URL"]` for your new endpoints.

---

## 4. Verification & Quality Gates

Run the full check suite locally before committing. These match the checks in [`.github/workflows/ci.yml`](../.github/workflows/ci.yml):

```bash
# 1. Code formatting
cargo fmt --check

# 2. Clippy lints (this repo denies warnings, redundant clones, and perf issues)
cargo clippy --all-targets --all-features -- -D warnings

# 3. Unit tests & doctests (no database required)
cargo test
cargo test --doc

# 4. PostgreSQL integration tests (requires running DB + DATABASE_URL in .env)
cargo test -- --ignored
```

To inspect your updated OpenAPI specification and test endpoints interactively:

1. Start the server with `ENABLE_SWAGGER=true` (the default in `.env.example`):

   ```bash
   cargo run
   ```

2. Open `http://localhost:3000/swagger-ui` in your browser or fetch `http://localhost:3000/api-docs/openapi.json`.
