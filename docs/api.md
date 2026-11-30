# API Reference

All endpoints accept and return `application/json` (except `DELETE /tasks/{id}`, which returns `204 No Content`). Every response includes:
- `x-request-id` for request correlation
- `x-ratelimit-limit` and `x-ratelimit-remaining` (plus `x-ratelimit-after` / `retry-after` on `429`)
- Security headers: `x-content-type-options: nosniff`, `x-frame-options: DENY`, `referrer-policy: no-referrer`, and `cache-control: no-store`

- **Swagger UI**: `http://localhost:3000/swagger-ui` (when `ENABLE_SWAGGER` is enabled)
- **OpenAPI JSON**: `http://localhost:3000/api-docs/openapi.json`

## Endpoints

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

## Task Model & Validation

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

## Request Examples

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

## Error Responses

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
| `408 Request Timeout` | Request exceeded `REQUEST_TIMEOUT_SECS` (default `15s`) |
| `413 Payload Too Large` | Request body exceeded `BODY_LIMIT_BYTES` (default `1 MiB`) |
| `429 Too Many Requests` | Client IP exceeded `RATE_LIMIT_RPS` / `RATE_LIMIT_BURST` |
| `500 Internal Server Error` | Unexpected database or internal failure (logged via `tracing`, never exposed to clients) |
| `503 Service Unavailable` | Readiness probe failed because PostgreSQL is unreachable |
