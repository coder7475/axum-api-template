# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-02

### Added

- Initial Axum 0.8 REST API starter template (`axum-api`) targeting Rust 1.100.1+ (2024 edition)
- PostgreSQL integration via SQLx 0.9 with connection pooling and SQL migrations (`migrations/20261130060752_create_tasks_table.sql`)
- Reference `tasks` CRUD service (`src/models/task.rs`, `src/db/tasks.rs`, `src/handlers/tasks.rs`, `src/routes/tasks.rs`)
- Structured error handling (`src/error.rs`) and health probe endpoints
- OpenAPI specification generation and Swagger UI integration via `utoipa` and `utoipa-swagger-ui`
- Per-IP rate limiting (`tower_governor`), concurrency and request body size limits, request IDs, timeouts, security headers, and configurable CORS (`tower` / `tower-http`)
- Structured JSON and pretty tracing via `tracing` and `tracing-subscriber`
- Environment-based configuration (`src/config.rs`, `.env.example`)
- Docker and Docker Compose setup (`Dockerfile`, `compose.yaml`, `.dockerignore`)
- Unit tests, doctests, and PostgreSQL integration tests (`tests/api_tests.rs`)
- Rustdoc comments and project documentation (`README.md`, `project-docs/`, `docs/rustdoc/README.md`)
- Community and repository governance files (`CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`, `LICENSE`) and CI workflow (`.github/workflows/ci.yml`)

[Unreleased]: https://github.com/coder7475/axum-api-template/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/coder7475/axum-api-template/releases/tag/v0.1.0
