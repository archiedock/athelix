# ============================================
# Athelix Docker Makefile
# ============================================

.PHONY: help build up down restart logs clean ps

help:
	@echo "Athelix Docker Deployment Commands"
	@echo "===================================="
	@echo "make build     - Build Docker images"
	@echo "make up       - Start all services"
	@echo "make down     - Stop all services"
	@echo "make restart  - Restart all services"
	@echo "make logs     - View logs"
	@echo "make clean    - Remove containers and volumes"
	@echo "make ps       - Show running containers"

# Build images
build:
	docker compose build

# Start services
up:
	docker compose up -d

# Stop services
down:
	docker compose down

# Restart services
restart:
	docker compose restart

# View logs
logs:
	docker compose logs -f

# Clean up
clean:
	docker compose down -v
	rm -rf nginx-cache

# Show containers
ps:
	docker compose ps
