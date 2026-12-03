# axum-api-template

> A production-ready Rust REST API starter template built with Axum, SQLx, and PostgreSQL—complete with per-IP rate limiting, concurrency & body limits, security headers, configurable CORS, OpenAPI docs, structured JSON/pretty tracing, health probes, and a reference `tasks` CRUD service.

[![CI](https://github.com/coder7475/axum-api-template/actions/workflows/ci.yml/badge.svg)](https://github.com/coder7475/axum-api-template/actions/workflows/ci.yml)
[![Rust](https://img.shields.io/badge/Rust-1.100.1%2B%20(2024)-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

## Quick Start

**Prerequisites**: [Rust](https://www.rust-lang.org/tools/install) (1.100.1+ / 2024 edition) and [Docker](https://docs.docker.com/get-docker/) (or PostgreSQL 18.7+).

```bash
git clone https://github.com/coder7475/axum-api-template.git my-service
cd my-service && rm -rf .git && git init
cp .env.example .env
docker compose up -d db
cargo run
```

Test the running API (or open Swagger UI at `http://localhost:3000/swagger-ui`):

```bash
curl -X POST http://localhost:3000/tasks \
  -H "Content-Type: application/json" \
  -d '{"title": "Ship Rust API", "description": "Verify endpoints"}'

curl http://localhost:3000/tasks
```

## Using This Template

1. **Rename the crate**: Update `name` in `Cargo.toml` (`axum-api`) and references in `src/main.rs`, `src/lib.rs`, `src/routes/tasks.rs`, `src/handlers/tasks.rs`, `tests/api_tests.rs`, `.env.example`, `compose.yaml`, and `Dockerfile`.
2. **Adapt the example domain**: Replace or extend the `tasks` reference resource (`src/models/task.rs`, `src/db/tasks.rs`, `src/handlers/tasks.rs`, `src/routes/tasks.rs`, and `migrations/`).
3. **Harden for production**: Review [SECURITY.md](SECURITY.md) before exposing the service publicly.

## Development & Testing

Optional local tools:

```bash
cargo install sqlx-cli --no-default-features --features rustls,postgres  # Migrations
cargo install cargo-watch                                                 # Hot-reload
```

Common commands:

```bash
cargo watch -x run                                              # Hot-reload server
sqlx migrate add <name>                                         # Create SQL migration
cargo fmt --check                                               # Format check
cargo clippy --all-targets --all-features -- -D warnings        # Lint check
cargo test                                                      # Unit tests
cargo test --doc                                                # Rustdoc doctests
cargo test -- --ignored                                         # PostgreSQL integration tests
cargo doc --no-deps --open                                      # Generate & open rustdoc HTML
```

## Deployment (Docker Compose)

1. Configure `.env` with strong credentials, `ENABLE_SWAGGER=false`, `LOG_FORMAT=json`, `CORS_ALLOWED_ORIGINS=https://your-domain.example`, and `RUST_LOG=info,axum_api=info,tower_http=info`.
2. Build and start the stack:

   ```bash
   docker compose up -d --build
   docker compose ps
   docker compose logs -f api
   ```

3. Terminate TLS in front of port `3000` with a reverse proxy (Nginx, Caddy, or Traefik) that forwards `X-Forwarded-For` / `X-Real-IP` for accurate per-IP rate limiting.

## Documentation

Start with the **[Onboarding Hub](docs/README.md)** or jump directly to the guide you need:

- [Codebase Orientation Map](docs/onboarding.md) — 1-line summary, 5-minute overview, module boundaries, and traced execution paths
- [Architecture & Codebase Orientation](project-docs/architecture.md) — Key files, request lifecycle, and project structure
- [Development Workflow Guide](project-docs/development-workflow.md) — Database migrations, seeding, creating new modules, and quality checks
- [API Reference](project-docs/api.md) — Endpoints, models, validation rules, examples, and error responses
- [Configuration](project-docs/configuration.md) — Application and Docker Compose environment variables
- [Rustdoc Guide](docs/rustdoc/README.md) — Generating HTML code documentation (`cargo doc`) and running doctests

## Contributing, Security & License

- **Contributing**: See [CONTRIBUTING.md](CONTRIBUTING.md) and our [Code of Conduct](CODE_OF_CONDUCT.md).
- **Security**: Report vulnerabilities privately per [SECURITY.md](SECURITY.md).
- **License**: [MIT License](LICENSE) © 2026 coder7475
