# Configuration

The server loads environment variables from `.env` at startup via `dotenvy` (see [`.env.example`](../.env.example)).

## Application Variables

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `DATABASE_URL` | Yes | — | PostgreSQL connection string (e.g., `postgres://user:password@localhost:5432/tasks`) |
| `PORT` | No | `3000` | TCP port the HTTP server binds to (`0.0.0.0:$PORT`) |
| `RUST_LOG` | No | `axum_api=debug,tower_http=debug` | Tracing filter directives for application and HTTP logs |
| `ENABLE_SWAGGER` | No | `true` | Serves `/swagger-ui` and `/api-docs/openapi.json` unless set to `false`, `0`, or `no` |

## Docker Compose Variables

[`compose.yaml`](../compose.yaml) reads these variables from `.env` when starting the `db` and `api` containers:

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `POSTGRES_USER` | No | `user` | PostgreSQL username |
| `POSTGRES_PASSWORD` | No | `password` | PostgreSQL password |
| `POSTGRES_DB` | No | `tasks` | PostgreSQL database name |
