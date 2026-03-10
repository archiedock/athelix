# Athelix

<p align="center">
  <strong>A modern Rust-based task orchestration and automation platform</strong>
</p>

<p align="center">
  <a href="https://github.com/athelix/athelix/actions/workflows/ci.yml">
    <img src="https://github.com/athelix/athelix/actions/workflows/ci.yml/badge.svg" alt="CI">
  </a>
  <a href="https://crates.io/crates/athelix">
    <img src="https://img.shields.io/crates/v/athelix.svg" alt="Crates.io">
  </a>
  <a href="https://docs.rs/athelix">
    <img src="https://docs.rs/athelix/badge.svg" alt="docs.rs">
  </a>
  <a href="https://opensource.org/licenses/MIT">
    <img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT">
  </a>
</p>

---

## Overview

Athelix is a powerful Rust-based task orchestration and automation platform designed for modern DevOps workflows. It provides a flexible engine for managing complex task dependencies, state synchronization, and skill-based automation across distributed systems.

### Key Features

- **Task Orchestration** - Advanced task state management with dependency tracking
- **Modular Architecture** - Pluggable core, API, CLI, and skills system
- **Multi-platform Support** - Runs on Linux, macOS, and Windows
- **Container Ready** - Full Docker and Docker Compose support
- **Production-Ready** - Built with Rust for performance and safety

## Project Structure

```
athelix/
├── crates/
│   ├── athelix-core/      # Core engine, models, storage, sync
│   ├── athelix-api/       # REST API server
│   ├── athelix-cli/       # Command-line interface
│   └── athelix-skills/    # Skill system for automation
├── src/                   # Main application entry
├── docker-compose.yml     # Docker Compose orchestration
├── Dockerfile             # Multi-stage Docker build
├── nginx.conf             # Nginx reverse proxy config
└── Makefile              # Development commands
```

## Quick Start

### Prerequisites

- **Rust** 1.75+ (with cargo)
- **Docker** 20.10+ (for containerized deployment)
- **Docker Compose** 2.0+ (optional, for orchestration)

### Option 1: Run with Docker (Recommended)

```bash
# Clone the repository
git clone https://github.com/athelix/athelix.git
cd athelix

# Start with Docker Compose
cp .env.example .env
make up

# View logs
make logs
```

The API will be available at `http://localhost:3000`

### Option 2: Run Locally

```bash
# Clone and build
git clone https://github.com/athelix/athelix.git
cd athelix
cargo build --release

# Run the binary
cargo run --release
```

## Configuration

### Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `RUST_LOG` | `info` | Logging level |
| `RUST_BACKTRACE` | `1` | Enable backtrace |
| `ATHELIX_PORT` | `3000` | API server port |
| `DATABASE_URL` | - | PostgreSQL connection |
| `REDIS_URL` | - | Redis connection |

Copy `.env.example` to `.env` and configure as needed.

### Docker Configuration

- **API**: `http://localhost:3000`
- **Nginx**: `http://localhost:80`
- **Nginx SSL**: `https://localhost:443`

## Development

```bash
# Build the project
cargo build

# Run tests
cargo test

# Run with hot-reload
cargo run

# Format code
cargo fmt

# Lint
cargo clippy -- -D warnings
```

### Using Makefile

```bash
make build     # Build Docker images
make up       # Start all services
make down     # Stop all services
make restart  # Restart all services
make logs     # View logs
make clean    # Remove containers and volumes
```

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/health` | Health check |
| GET | `/api/v1/status` | Service status |
| POST | `/api/v1/tasks` | Create task |
| GET | `/api/v1/tasks` | List tasks |
| GET | `/api/v1/tasks/:id` | Get task details |

## CI/CD

This project uses GitHub Actions for continuous integration:

- **CI Pipeline**: Runs on every push and PR
  - Code formatting check (rustfmt)
  - Linting (clippy)
  - Multi-platform tests (Linux, macOS, Windows)
  - Security audit

- **Publish Pipeline**: Runs on release
  - Publish to crates.io
  - Create binary releases

## Supported Platforms

| Platform | Architecture |
|----------|-------------|
| Linux | x64, ARM64 |
| macOS | x64, ARM64 |
| Windows | x64 |

## License

MIT License - see [LICENSE](LICENSE) for details.

## Contributing

Contributions are welcome! Please read our [Contributing Guide](CONTRIBUTING.md) first.

---

<p align="center">
  Made with ❤️ by the Athelix Team
</p>
