# Contributing to axum-api-template

Thank you for your interest in improving `axum-api-template`! This repository is a starter backend template for building REST APIs with Rust, Axum, SQLx, and PostgreSQL. Contributions that improve template clarity, reliability, developer experience, or security are very welcome.

## Ways to Contribute

- **Bug reports**: Open an issue describing the problem, your environment (OS, Rust version, Docker version), and steps to reproduce.
- **Enhancements & suggestions**: Open an issue to discuss improvements before making large changes. Because this is a minimal starter template, we aim to keep dependencies and abstractions lean.
- **Pull requests**: Fix bugs, improve documentation, add tests, or refine existing patterns.

## Development Setup

1. Fork the repository and clone your fork:

   ```bash
   git clone https://github.com/<your-username>/axum-api-template.git
   cd axum-api-template
   ```

2. Copy the example environment file and start PostgreSQL:

   ```bash
   cp .env.example .env
   docker compose up -d db
   ```

3. Run the API locally:

   ```bash
   cargo run
   ```

## Pull Request Workflow

1. Create a feature branch from `main`:

   ```bash
   git checkout -b feat/short-description
   ```

2. Keep commits focused and use [Conventional Commits](https://www.conventionalcommits.org/) (e.g., `feat:`, `fix:`, `docs:`, `chore:`, `test:`).
3. Ensure all formatting, linting, and tests pass before opening a PR:

   ```bash
   cargo fmt --check
   cargo clippy --all-targets --all-features -- -D warnings
   cargo test
   ```

   If your changes touch database queries, migrations, or HTTP handlers, also run the PostgreSQL-backed integration tests:

   ```bash
   cargo test -- --ignored
   ```

4. Update `README.md` or OpenAPI annotations (`utoipa`) if you change configuration, endpoints, or project structure.
5. Open a pull request against `main` with a clear summary of what changed and why.

## Code Style & Guidelines

- Follow standard Rust idioms and keep `rustfmt` / `clippy` clean with zero warnings.
- Keep the template modular (`models`, `db`, `handlers`, `routes`, `error`) and avoid unnecessary abstractions.
- Never commit `.env` files, secrets, or local build artifacts.
