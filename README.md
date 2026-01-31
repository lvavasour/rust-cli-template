# Rust CLI Template

A production-grade Rust workspace template for building command-line tools with comprehensive CI/CD, testing, and automation.

## Features

- 🏗️ **Workspace Structure**: Multi-crate setup supporting scalable CLI development
- 🧪 **Comprehensive Testing**: Unit, integration, and snapshot tests with `cargo-nextest`
- 🔍 **Code Quality**: Strict linting with Clippy, formatting with rustfmt
- 🔒 **Security**: Automated dependency auditing with `cargo-audit`
- ⚙️ **Configuration**: Multi-source config (YAML files + environment variables)
- 📝 **Logging**: Structured logging with `tracing`
- 🚀 **CI/CD**: GitHub Actions for testing, building, and releases
- 📦 **Release Automation**: Changelog generation with `git-cliff`
- 🪝 **Pre-commit Hooks**: Local quality gates before pushing
- 🛠️ **Task Automation**: Common tasks via Taskfile

## Quick Start

### Prerequisites

- Rust 1.75 or later
- [Task](https://taskfile.dev/) - for task automation (optional)
- [cargo-nextest](https://nexte.st/) - for faster test execution (optional, requires Rust 1.89+)
- [cargo-audit](https://github.com/RustSec/rustsec/tree/main/cargo-audit) - for security audits (optional)

```bash
# Minimal setup (just Rust)
# Rust 1.75+ is included

# Optional: Install additional tools
cargo install cargo-audit
brew install go-task  # or see https://taskfile.dev/installation/

# Note: cargo-nextest requires Rust 1.89+
# Use regular cargo test on older Rust versions
```

### Installation

Clone this template and customize:

```bash
git clone https://github.com/Lewis.Vavasour/rust-cli-template.git my-cli-tool
cd my-cli-tool

# Update project metadata in Cargo.toml files
# Update binary name in crates/cli/Cargo.toml

# Build and test
./check.sh  # or: task check (if Task is installed)
```

### Usage

```bash
# Build the project
cargo build

# Run the CLI
cargo run -p cli -- --help

# Run a command
cargo run -p cli -- run my-task

# Generate shell completions
cargo run -p cli -- completions bash > mycli.bash
```

## Configuration

### YAML Configuration

Copy the example config and customize:

```bash
cp config.example.yaml config.yaml
```

Configuration files are loaded from (in order of precedence):

1. `./config.yaml` (current directory)
2. `~/.config/mycli/config.yaml` (user home)

### Environment Variables

Copy the example environment file:

```bash
cp .env.example .env
```

Environment variables override YAML configuration:

- `RUST_LOG` - Set logging level (trace, debug, info, warn, error)
- `APP_*` - Override any config value (e.g., `APP_APP_NAME=mycli`)

## Development

### Running Tests

```bash
# Quick check (format + build + test)
./check.sh

# Or using Task (if installed)
task test

# Run all tests
cargo test --all-features

# Run specific test
cargo test test_name
```

### Code Quality

```bash
# Run all quality checks (fmt, build, test)
./check.sh

# Or using Task (if installed)
task check

# Format code
cargo fmt --all

# Run linter (requires rustup component add clippy)
cargo clippy --all-targets --all-features -- -D warnings
```

### Pre-commit Hooks

Install pre-commit hooks to catch issues locally:

```bash
# Install pre-commit (if not already installed)
pip install pre-commit

# Install hooks
pre-commit install

# Run manually
pre-commit run --all-files
```

## Development Scripts

### Quick Check Script

The `check.sh` script runs essential checks without requiring Task:

```bash
./check.sh  # Runs: format check, build, tests
```

### Task Commands (Optional)

If you have [Task](https://taskfile.dev/) installed, you can use these commands:

```bash
task                # List all available tasks
task build          # Build the project
task test           # Run tests
task check          # Run all checks (fmt, test)
task install        # Install binary to ~/.cargo/bin
task completions    # Generate shell completions
task clean          # Clean build artifacts
```

See `Taskfile.yaml` for all available tasks.

## Project Structure

```
rust-cli-template/
├── crates/
│   ├── cli/              # Main binary crate
│   │   ├── src/
│   │   │   ├── main.rs   # Entry point
│   │   │   ├── cli.rs    # CLI definitions
│   │   │   ├── config.rs # Configuration
│   │   │   └── commands/ # Command implementations
│   │   └── tests/        # Integration tests
│   └── core/             # Shared library crate
│       ├── src/
│       │   ├── lib.rs    # Library entry
│       │   └── error.rs  # Error types
│       └── tests/        # Unit tests
├── .github/
│   └── workflows/        # CI/CD workflows
├── docs/                 # Additional documentation
├── Taskfile.yaml         # Task automation
└── Cargo.toml           # Workspace manifest
```

See [ARCHITECTURE.md](docs/ARCHITECTURE.md) for detailed architecture documentation.

## Release Process

This project uses semantic versioning and automated changelog generation.

### Creating a Release

1. Update version in `Cargo.toml`:

   ```toml
   [workspace.package]
   version = "0.2.0"
   ```

2. Commit the version bump:

   ```bash
   git add Cargo.toml
   git commit -m "chore: bump version to 0.2.0"
   ```

3. Create and push a tag:

   ```bash
   git tag v0.2.0
   git push origin main --tags
   ```

4. GitHub Actions will automatically:
   - Generate changelog from conventional commits
   - Create a GitHub release
   - Build and attach binary artifacts

### Conventional Commits

Use conventional commit messages for automatic changelog generation:

- `feat:` - New features
- `fix:` - Bug fixes
- `docs:` - Documentation changes
- `perf:` - Performance improvements
- `refactor:` - Code refactoring
- `test:` - Test changes
- `chore:` - Maintenance tasks

Example: `feat: add support for config file validation`

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development guidelines and contribution process.

## License

This template is available under your choice of:

- MIT License
- Apache License 2.0

See `LICENSE` file for details. Update this section with your chosen license.

## Acknowledgments

Built with:

- [Clap](https://github.com/clap-rs/clap) - CLI argument parsing
- [Tracing](https://github.com/tokio-rs/tracing) - Structured logging
- [Anyhow](https://github.com/dtolnay/anyhow) - Error handling
- [cargo-nextest](https://nexte.st/) - Fast test runner
- [git-cliff](https://git-cliff.org/) - Changelog generation
