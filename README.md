# Athelix

A Rust project with multi-platform CI/CD support.

## Build Status

![CI](https://github.com/athelix/athelix/actions/workflows/ci.yml/badge.svg)

## Supported Platforms

- Linux (x64, ARM64)
- macOS (x64, ARM64)
- Windows (x64)

## Development

```bash
cargo build
cargo test
cargo run
```

## CI/CD

This project uses GitHub Actions for continuous integration and deployment:

- **CI**: Runs on every push and PR, includes:
  - Code formatting check (rustfmt)
  - Linting (clippy)
  - Tests on multiple platforms
  - Security audit

- **Publish**: Runs on release, publishes to crates.io and creates binary releases
