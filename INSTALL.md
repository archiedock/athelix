# Athelix Installation Guide

Complete installation instructions for Athelix on various platforms.

## Table of Contents

1. [Docker Installation (Recommended)](#docker-installation-recommended)
2. [Local Installation](#local-installation)
3. [Production Deployment](#production-deployment)
4. [Configuration](#configuration)
5. [Verification](#verification)
6. [Uninstallation](#uninstallation)

---

## Docker Installation (Recommended)

### Prerequisites

- Docker 20.10 or higher
- Docker Compose 2.0 or higher
- 2GB RAM available
- 10GB disk space

### Steps

#### 1. Clone the Repository

```bash
git clone https://github.com/athelix/athelix.git
cd athelix
```

#### 2. Configure Environment

```bash
# Copy environment template
cp .env.example .env

# Review and edit configuration
vim .env
```

Key variables to configure:

| Variable | Description | Default |
|----------|-------------|---------|
| `ATHELIX_PORT` | API server port | `3000` |
| `NGINX_PORT` | HTTP port | `80` |
| `NGINX_SSL_PORT` | HTTPS port | `443` |
| `RUST_LOG` | Log level | `info` |
| `DATABASE_URL` | PostgreSQL connection | (optional) |
| `REDIS_URL` | Redis connection | (optional) |

#### 3. Build and Start

```bash
# Build Docker images
make build

# Start services
make up
```

#### 4. Verify Installation

```bash
# Check service health
curl http://localhost:3000/health

# Check container status
docker compose ps
```

---

## Local Installation

### Prerequisites

- **Rust**: 1.75 or higher
- **Cargo**: Comes with Rust
- **System dependencies**:
  - Linux: `build-essential`, `pkg-config`, `libssl-dev`
  - macOS: Xcode Command Line Tools
  - Windows: Visual Studio Build Tools

### Install Rust

```bash
# Install Rust (if not installed)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Source environment
source ~/.cargo/env

# Verify installation
rustc --version
cargo --version
```

### Build Athelix

```bash
# Clone repository
git clone https://github.com/athelix/athelix.git
cd athelix

# Build release version
cargo build --release

# The binary will be at:
# target/release/athelix
```

### Run Athelix

```bash
# Run with default settings
cargo run --release

# Or use the built binary
./target/release/athelix
```

### Environment Variables (Local)

```bash
# Set environment variables
export RUST_LOG=debug
export RUST_BACKTRACE=1
export ATHELIX_PORT=3000
export DATABASE_URL=postgresql://user:pass@localhost/athelix
export REDIS_URL=redis://localhost:6379

# Run
cargo run --release
```

---

## Production Deployment

### Docker Compose (Production)

```bash
# Clone and setup
git clone https://github.com/athelix/athelix.git
cd athelix

# Create production .env
cat > .env << EOF
RUST_LOG=info
RUST_BACKTRACE=1
ATHELIX_PORT=3000
NGINX_PORT=80
NGINX_SSL_PORT=443
DATABASE_URL=postgresql://user:password@postgres:5432/athelix
REDIS_URL=redis://redis:6379
EOF

# Start with production settings
docker compose -f docker-compose.yml up -d
```

### SSL/TLS Configuration

1. Place your SSL certificate in `./ssl/cert.pem`
2. Place your private key in `./ssl/key.pem`
3. The Nginx configuration will automatically enable HTTPS

### Database Setup (Optional)

Athelix can use PostgreSQL for persistent storage:

```bash
# Add to docker-compose.yml or use external database
DATABASE_URL=postgresql://user:password@your-host:5432/athelix
```

### Monitoring

```bash
# View logs
make logs

# Check resource usage
docker stats
```

---

## Configuration

### .env File Example

```bash
# Application
RUST_LOG=info
RUST_BACKTRACE=1
ATHELIX_PORT=3000

# Nginx
NGINX_PORT=80
NGINX_SSL_PORT=443

# Database (optional)
DATABASE_URL=postgresql://user:password@localhost:5432/athelix

# Redis (optional)
REDABASE_URL=redis://localhost:6379

# SSL (production)
SSL_CERT_PATH=./ssl/cert.pem
SSL_KEY_PATH=./ssl/key.pem
```

### Port Configuration

If ports are already in use:

```bash
# Edit .env
ATHELIX_PORT=3001
NGINX_PORT=8080

# Restart
make down && make up
```

---

## Verification

### Health Check

```bash
# Docker
curl http://localhost:3000/health

# Local
curl http://localhost:3000/health
```

Expected response:
```json
{
  "status": "ok",
  "version": "0.1.0"
}
```

### Check Logs

```bash
# Docker
make logs

# Or
docker compose logs -f athelix-api
```

### API Endpoints

| Endpoint | Method | Description |
|----------|--------|-------------|
| `/health` | GET | Health check |
| `/api/v1/status` | GET | Service status |
| `/api/v1/tasks` | GET | List tasks |
| `/api/v1/tasks` | POST | Create task |

---

## Uninstallation

### Docker

```bash
# Stop and remove containers
make down

# Remove volumes (data will be lost)
make clean

# Remove repository
cd ..
rm -rf athelix
```

### Local Build

```bash
# Remove repository
cd ..
rm -rf athelix

# Optionally remove Rust (if no longer needed)
rustup self uninstall
```

---

## Troubleshooting

### Permission Denied

```bash
# Linux: Fix ownership
sudo chown -R $USER:$USER athelix/
```

### Port Already in Use

```bash
# Find what's using the port
lsof -i :3000

# Change port in .env
```

### Out of Memory

```bash
# Increase Docker memory allocation
# Docker Desktop > Settings > Resources
```

### Build Fails

```bash
# Clean and rebuild
cargo clean
cargo build --release
```

---

## Next Steps

- Read the [API Documentation](API.md)
- Check [Configuration Options](CONFIG.md)
- Join our [Community](https://github.com/athelix/athelix/discussions)

---

**Support**: https://github.com/athelix/athelix/issues
