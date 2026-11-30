# Security Policy

## Supported Versions

Because this repository is a starter template, security updates are applied to the `main` branch. If you have forked or generated a new project from this template, you are responsible for keeping your downstream dependencies and configuration up to date.

| Branch / Version | Supported |
| ---------------- | --------- |
| `main`           | Yes       |

## Reporting a Vulnerability

**Please do not report security vulnerabilities through public GitHub issues.**

If you discover a security vulnerability in this template, please report it privately:

1. **GitHub Security Advisories** (preferred): Open a private advisory via the repository's **Security -> Advisories** tab on GitHub (`https://github.com/coder7475/axum-api-template/security/advisories/new`).
2. **Email**: Send details to `robiulhossain7475@gmail.com` with the subject `[SECURITY] axum-api-template: <short description>`.

Please include:
- A clear description of the vulnerability and its potential impact.
- Steps to reproduce or a minimal proof of concept.
- Any affected files, endpoints, or dependencies.

You can expect an initial acknowledgment within **72 hours** and regular status updates until the issue is resolved or mitigated.

## Security Checklist for Projects Built from This Template

Before deploying an API based on this template to production, review the following:

- **Secrets & Environment Variables**: Never commit `.env` files or credentials. Replace all default values in `.env.example` (such as `POSTGRES_PASSWORD`) with strong, randomly generated secrets.
- **TLS / HTTPS**: Terminate TLS in front of the service using a reverse proxy (e.g., Nginx, Caddy, or Traefik). Do not expose plain HTTP directly to the public internet.
- **Authentication & Authorization**: This starter template does not include authentication, authorization, or rate limiting out of the box. Add appropriate middleware (e.g., JWT/OAuth2, API keys, `tower-governor`) before exposing endpoints publicly.
- **CORS**: Configure `tower_http::cors::CorsLayer` explicitly for your allowed origins if browsers will call the API directly.
- **Database Exposure**: Keep PostgreSQL bound to `127.0.0.1` or an internal Docker network rather than a public interface.
- **Dependency Auditing**: Regularly run `cargo audit` and enable Dependabot or Renovate to catch vulnerable crates.
