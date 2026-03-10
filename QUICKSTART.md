# Athelix Quick Start Guide

Get up and running with Athelix in under 5 minutes!

## Prerequisites

| Tool | Version | Install |
|------|---------|---------|
| Docker | 20.10+ | [docker.com](https://docker.com) |
| Docker Compose | 2.0+ | Included with Docker Desktop |
| Git | Any | Pre-installed on most systems |

---

## Step 1: Clone the Repository

```bash
git clone https://github.com/athelix/athelix.git
cd athelix
```

## Step 2: Configure Environment

```bash
# Copy the example environment file
cp .env.example .env

# Edit .env (optional - defaults work out of the box)
vim .env
```

## Step 3: Start Athelix

```bash
# Start all services (Athelix API + Nginx)
make up
```

Expected output:
```
[+] Running 3/3
 ✔ Container athelix-api    Started
 ✔ Container athelix-nginx  Started
 ✔ Network athelix-network  Created
```

## Step 4: Verify It's Running

```bash
# Check container status
make ps

# Test the API
curl http://localhost:3000/health
```

Expected response:
```json
{"status":"ok","version":"0.1.0"}
```

---

## What's Next?

### View Logs
```bash
make logs
```

### Access the API
- **HTTP**: http://localhost:3000
- **Nginx**: http://localhost:80

### Stop Athelix
```bash
make down
```

---

## Alternative: Run Locally (No Docker)

If you prefer running without Docker:

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Build
cargo build --release

# Run
cargo run --release
```

The API will be available at http://localhost:3000

---

## Common Issues

### Port Already in Use

If port 3000 or 80 is busy, edit `.env`:

```bash
ATHELIX_PORT=3001
NGINX_PORT=8080
```

Then restart:
```bash
make down && make up
```

### Permission Denied (Linux)

If you get permission errors:

```bash
sudo chown -R $USER:$USER .
make up
```

---

## Next Steps

- Read the [Installation Guide](INSTALL.md) for detailed setup
- Check the [API Documentation](API.md) for endpoint references
- Explore [Configuration Options](CONFIG.md) for production部署

---

**Need Help?**  
Open an issue: https://github.com/athelix/athelix/issues
