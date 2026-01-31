# Security Policies

## Dependency Management

- All dependencies must be audited for security vulnerabilities using `cargo-audit`.
- Run `task audit` locally before pushing significant changes.
- Use `cargo-deny` to manage licenses and prohibited crates.

## Error Handling & Panics

- Avoid exposing internal error details to end-users unless explicitly intended.
- `panic!`, `unwrap()`, and `expect()` are forbidden in core logic to prevent unexpected crashes.

## Credentials

- Never commit secrets or credentials.
- Use `.env` files for local development (gitignored).
- Access secrets via environment variables or secure configuration loaders.
