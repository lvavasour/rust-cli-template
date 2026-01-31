# Architecture

## Overview

This project uses a Cargo workspace structure to support building complex CLI tools with shared functionality. The architecture is designed to scale from simple single-binary tools to multi-binary projects with shared libraries.

## Workspace Structure

```
rust-cli-template/
├── crates/
│   ├── cli/          # Main binary crate
│   └── core/         # Shared library crate
```

### CLI Crate (`crates/cli`)

The CLI crate contains the main binary and application-specific logic:

- **Entry Point** (`main.rs`): Initializes tracing, loads configuration, and dispatches commands
- **CLI Definitions** (`cli.rs`): Clap-based argument parsing and command structure
- **Configuration** (`config.rs`): Multi-source configuration loading (YAML files + env vars)
- **Commands** (`commands/`): Command implementation and business logic

### Core Crate (`crates/core`)

The core crate provides shared functionality that can be used by multiple binaries:

- **Error Types**: Reusable error definitions using `thiserror`
- **Common Utilities**: Shared business logic and utilities
- **Domain Models**: Shared data structures

## Configuration Strategy

Configuration follows a layered approach with clear precedence:

1. **Environment Variables** (highest priority) - Runtime overrides
2. **Config Files** - Persistent settings
   - `./config.yaml` (current directory)
   - `~/.config/mycli/config.yaml` (user home)
3. **Defaults** (lowest priority) - Fallback values

Environment variables use the `APP_` prefix and can override any config value.

## Error Handling

- **Applications** (`cli`): Use `anyhow` for ergonomic error handling with context
- **Libraries** (`core`): Use `thiserror` for typed, composable errors

This separation ensures libraries remain reusable while applications get convenient error handling.

## Logging and Observability

Uses the `tracing` ecosystem for structured logging:

- **Simple Setup**: Basic subscriber with env filter
- **Structured Logs**: Supports fields and spans
- **Growth Path**: Easy to add more subscribers (files, metrics, etc.)

Control logging via the `RUST_LOG` environment variable.

## Testing Strategy

- **Unit Tests**: Inline with code using `#[cfg(test)]`
- **Integration Tests**: In `tests/` directory
- **Snapshot Tests**: Using `insta` for CLI output verification
- **Fast Execution**: `cargo-nextest` for parallel test running

## Development Workflow

1. Make changes
2. Run `task check` locally (format + lint + test)
3. Commit with conventional commit messages
4. Push to GitHub
5. CI validates all checks
6. Merge when approved

## Release Process

1. Update version in `Cargo.toml`
2. Create git tag: `git tag v0.2.0`
3. Push tag: `git push --tags`
4. GitHub Actions automatically:
   - Generates changelog with `git-cliff`
   - Creates GitHub release
   - Builds and attaches binaries

## Future Growth

The workspace structure supports easy extension:

- Add new binary crates for additional tools
- Extract common functionality into `core`
- Add specialized library crates as needed
- Share dependencies via workspace configuration
