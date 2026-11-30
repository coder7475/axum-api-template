# Rustdoc (Code & Crate Documentation)

This project uses **`rustdoc`** (via `cargo doc`) to generate searchable HTML API documentation directly from `///` and `//!` doc comments in `src/`.

## Generating & Viewing Docs Locally

```bash
# Build documentation for this crate only and open it in your browser
cargo doc --no-deps --open

# Build documentation including all dependencies
cargo doc --open
```

The generated HTML entry point is written to `target/doc/axum_api/index.html` (ignored by Git via `.gitignore`).

## Running Doctests

Code blocks inside `///` and `//!` doc comments are compiled and executed by Cargo:

```bash
cargo test --doc
```

## Authoring Conventions

- **`//!` (inner doc comments)**: Used at the top of `src/lib.rs` to document the crate overview and module map.
- **`///` (outer doc comments)**: Used on public modules, structs, enums, traits, and functions (`app`, `config`, `db`, `error`, `handlers`, `models`, `routes`).
- **`//` (regular comments)**: Reserved for internal implementation notes explaining *why*, not *what*.

## Static Hosting (CI / GitHub Pages)

To publish `rustdoc` output in CI without committing generated HTML to Git, copy `target/doc` as a build artifact or deploy it in a workflow step:

```bash
cargo doc --no-deps --locked
# Output directory: target/doc/
```
