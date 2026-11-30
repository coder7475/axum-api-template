# Configuration

The server loads environment variables from `.env` at startup via `dotenvy` (see [`.env.example`](../.env.example)).

## Application Variables

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `DATABASE_URL` | Yes | — | PostgreSQL connection string (e.g., `postgres://user:password@localhost:5432/tasks`) |
| `PORT` | No | `3000` | TCP port the HTTP server binds to (`0.0.0.0:$PORT`) |
| `RUST_LOG` | No | `axum_api=debug,tower_http=debug` | Tracing filter directives for application and HTTP logs |
| `LOG_FORMAT` | No | `pretty` | Log output format: `pretty` or `json` |
| `ENABLE_SWAGGER` | No | `true` | Serves `/swagger-ui` and `/api-docs/openapi.json` unless set to `false`, `0`, or `no` |
| `CORS_ALLOWED_ORIGINS` | No | `""` (none) | Comma-separated allowed CORS origins (or `*` for any) |
| `REQUEST_TIMEOUT_SECS` | No | `15` | Per-request timeout in seconds (`408 Request Timeout`) |
| `BODY_LIMIT_BYTES` | No | `1048576` | Maximum request body size in bytes (`413 Payload Too Large`) |
| `RATE_LIMIT_RPS` | No | `60` | Sustained per-IP rate limit in requests/second (`429 Too Many Requests`) |
| `RATE_LIMIT_BURST` | No | `120` | Token-bucket burst capacity per IP |
| `MAX_CONCURRENT_REQUESTS` | No | `256` | Maximum in-flight concurrent requests |
| `DB_MIN_CONNECTIONS` | No | `2` | Minimum idle PostgreSQL pool connections |
| `DB_MAX_CONNECTIONS` | No | `10` | Maximum PostgreSQL pool connections |

## Docker Compose Variables

[`compose.yaml`](../compose.yaml) reads these variables from `.env` when starting the `db` and `api` containers:

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `POSTGRES_USER` | No | `user` | PostgreSQL username |
| `POSTGRES_PASSWORD` | No | `password` | PostgreSQL password |
| `POSTGRES_DB` | No | `tasks` | PostgreSQL database name |
