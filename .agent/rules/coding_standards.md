# Coding Standards

This document defines the coding standards for the Rust CLI project.

## Rust Best Practices

- **Safety**: No `unsafe` code unless absolutely necessary and documented.
- **Error Handling**:
  - Use `anyhow` for application/binary crates.
  - Use `thiserror` for library crates.
  - Avoid `unwrap()`, `expect()`, and `panic!()` in production code. Use `anyhow!` or `Result`.
- **Formatting**: Code must be formatted with `rustfmt` (run via `task fmt`).
- **Lints**: All code must pass `clippy` lints with `-D warnings`.

## Documentation

- All public functions and modules must have doc comments (`///`).
- Keep `README.md` and `docs/` updated with architectural changes.

## Git Workflow

- Use **Conventional Commits** for all messages.
- Commits must be validated by `commitizen` via pre-commit hooks.
