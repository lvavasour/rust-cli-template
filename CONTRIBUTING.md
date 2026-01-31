# Contributing to Rust CLI Template

Thank you for your interest in contributing! This document provides guidelines for contributing to this project.

## Development Setup

### Prerequisites

Ensure you have the following installed:

- Rust 1.75 or later
- [Task](https://taskfile.dev/)
- [cargo-nextest](https://nexte.st/)
- [cargo-audit](https://github.com/RustSec/rustsec/tree/main/cargo-audit)
- [pre-commit](https://pre-commit.com/) (optional but recommended)

### Initial Setup

1. Fork and clone the repository
2. Install development dependencies:
   ```bash
   cargo install cargo-nextest cargo-audit
   brew install go-task
   ```
3. Install pre-commit hooks (optional):
   ```bash
   pip install pre-commit
   pre-commit install
   ```

## Development Workflow

### Making Changes

1. Create a new branch:

   ```bash
   git checkout -b feature/your-feature-name
   ```

2. Make your changes

3. Run quality checks:

   ```bash
   task check
   ```

4. Commit with conventional commit messages (see below)

5. Push and create a pull request

### Code Standards

#### Formatting

All code must be formatted with `rustfmt`:

```bash
task fmt
```

#### Linting

Code must pass Clippy with no warnings:

```bash
task lint
```

The project uses strict Clippy settings:

- Pedantic lints enabled (as warnings locally, errors in CI)
- `unwrap()`, `expect()`, and `panic!()` are forbidden
- Use proper error handling with `anyhow` or `Result`

#### Testing

All new features and bug fixes must include tests:

- **Unit tests**: Place inline with code using `#[cfg(test)]`
- **Integration tests**: Add to `tests/` directory
- **Snapshot tests**: Use `insta` for CLI output verification

Run tests with:

```bash
task test
```

### Commit Message Format

This project follows [Conventional Commits](https://www.conventionalcommits.org/).

Format: `<type>(<scope>): <description>`

**Types**:

- `feat`: New feature
- `fix`: Bug fix
- `docs`: Documentation changes
- `style`: Code style changes (formatting, etc.)
- `refactor`: Code refactoring
- `perf`: Performance improvements
- `test`: Adding or updating tests
- `chore`: Maintenance tasks

**Examples**:

```
feat(cli): add support for YAML configuration
fix(core): handle empty input validation
docs: update installation instructions
test(cli): add integration tests for run command
```

### Pull Request Process

1. Ensure all tests pass and code is formatted
2. Update documentation if needed
3. Update CHANGELOG.md if making significant changes
4. Create a pull request with a clear description
5. Wait for CI to pass
6. Request review from maintainers

### Code Review Guidelines

When reviewing code, consider:

- **Correctness**: Does it work as intended?
- **Testing**: Are there adequate tests?
- **Documentation**: Is it well-documented?
- **Error Handling**: Are errors properly handled?
- **Performance**: Are there obvious performance issues?
- **Security**: Are there security concerns?

## Project Structure

Understanding the codebase:

```
crates/
├── cli/              # Main binary - application logic
│   ├── src/
│   │   ├── main.rs   # Entry point, initialization
│   │   ├── cli.rs    # Clap CLI definitions
│   │   ├── config.rs # Configuration loading
│   │   └── commands/ # Command implementations
│   └── tests/        # Integration tests
└── core/             # Shared library - reusable logic
    ├── src/
    │   ├── lib.rs    # Library exports
    │   └── error.rs  # Error types
    └── tests/        # Unit tests
```

### Adding New Commands

1. Add command enum variant in `crates/cli/src/cli.rs`
2. Implement handler in `crates/cli/src/commands/mod.rs`
3. Add integration tests in `crates/cli/tests/`
4. Update documentation

### Adding New Crates

1. Create new crate in `crates/`
2. Add to workspace members in root `Cargo.toml`
3. Use workspace dependencies where possible
4. Document the crate's purpose in README

## Testing

### Running Tests Locally

```bash
# Run all tests
task test

# Run tests for specific crate
cargo nextest run -p cli

# Run specific test
cargo nextest run test_name

# Run with output
cargo nextest run -- --nocapture
```

### Writing Good Tests

- **Test behavior, not implementation**
- **Use descriptive test names**
- **One assertion per test when possible**
- **Use snapshot tests for complex output**
- **Mock external dependencies**

Example:

```rust
#[test]
fn test_config_loads_from_env_vars() {
    std::env::set_var("APP_APP_NAME", "test-app");
    let config = AppConfig::load().expect("config should load");
    assert_eq!(config.app.name, "test-app");
}
```

## Documentation

### Code Documentation

- Document all public APIs with `///` doc comments
- Include examples in doc comments when helpful
- Use `#[doc(hidden)]` for internal APIs
- Run `cargo doc --open` to preview documentation

### README and Guides

- Keep README.md up to date with new features
- Add architecture notes to `docs/ARCHITECTURE.md`
- Update examples when APIs change

## Performance

- Profile before optimizing
- Use `cargo bench` for benchmarks
- Avoid premature optimization
- Document performance-critical code

## Security

- Never commit secrets or credentials
- Use `.env` for local secrets (gitignored)
- Review dependencies with `cargo audit`
- Follow secure coding practices

## Questions?

If you have questions about contributing:

- Check existing issues and pull requests
- Open a new issue for discussion
- Reach out to maintainers

## License

By contributing, you agree that your contributions will be licensed under the same license as the project (MIT OR Apache-2.0).
