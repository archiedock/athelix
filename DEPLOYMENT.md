# Athelix Deployment Guide

## 架构概览

更新后的部署架构采用分离式设计：

```
┌─────────────────────────────────────┐
│         Nginx (Port 80/443)         │
│    (Reverse Proxy & Load Balancer)  │
├─────────────────┬───────────────────┤
│                 │                   │
│     /api/*      │        /           │
│                 │                   │
v                 v                   v
┌──────────────────┐      ┌──────────────────┐
│  Athelix API     │      │  Athelix Board   │
│  (Rust + Axum)  │      │  (Vue 3 + Vite)  │
│  :3000           │      │  :80 (internal)  │
└──────────────────┘      └──────────────────┘
```

## 服务配置

### 1. Nginx (nginx:alpine)
- **职责**: 反向代理、路由、CORS、缓存管理
- **端口**: 80 (HTTP), 443 (HTTPS)
- **配置**: `board/nginx.conf` (默认) 或 `nginx.conf` (生产)

### 2. Athelix API (Rust + Axum)
- **职责**: RESTful API、任务管理、状态机
- **端口**: 3000 (内部网络)
- **健康检查**: GET `/api/health`

### 3. Athelix Board (Vue 3)
- **职责**: 前端 Web UI
- **端口**: 80 (内部网络)
- **构建**: Node.js 20 多阶段构建

## 快速启动

### 前置条件
- Docker & Docker Compose
- 至少 2GB 可用内存

### 开发环境启动
```bash
# 进入项目根目录
cd /root/workspace/athelix

# 构建并启动所有服务
docker compose up -d

# 查看日志
docker compose logs -f

# 检查服务状态
docker compose ps

# 停止服务
docker compose down
```

### 访问应用
- **Web UI**: http://localhost
- **API**: http://localhost/api
- **健康检查**: http://localhost/api/health

## Nginx 配置说明

### 简化配置 (`board/nginx.conf`) - 推荐用于开发/轻量部署
特点：
- ✓ 轻量、易维护
- ✓ 适合单域名、HTTP/HTTPS 自动转发
- ✓ 包含 SPA 路由处理 (try_files)
- ✓ 基本安全头、缓存策略
- ✓ CORS 支持

**使用场景**: 开发、演示、轻量生产部署

### 高级配置 (`nginx.conf`) - 生产级
特点：
- ✓ 完整的 SSL/TLS 配置
- ✓ 独立的 HTTP/HTTPS 块
- ✓ 速率限制 (Rate Limiting)
- ✓ OCSP Stapling
- ✓ 安全头详配
- ✓ 日志包含响应时间
- ✓ 上游服务健康检查

**使用场景**: 生产环境、高可用、需要 HTTPS

## 数据持久化

### 命名卷
| 卷名 | 用途 | 挂载点 |
|------|------|--------|
| `athelix-data` | 应用数据 | `/data` |
| `athelix-logs` | 应用日志 | `/var/log/athelix` |
| `nginx-cache` | Nginx 缓存 | `/var/cache/nginx` |
| `nginx-logs` | Nginx 日志 | `/var/log/nginx` |

### 查看日志
```bash
# 应用日志
docker compose logs athelix-api

# Nginx 日志
docker compose logs nginx

# 板 UI 日志
docker compose logs athelix-board
```

## HTTPS 生产部署

### 配置 SSL 证书
```bash
# 创建 SSL 目录
mkdir -p ssl

# 放置证书文件
# - ssl/cert.pem       (公钥)
# - ssl/key.pem        (私钥)
# - ssl/chain.pem      (中间证书，OCSP Stapling 用)
```

### 使用高级配置
```bash
# 切换为生产配置
docker compose down
# 编辑 docker-compose.yml，改为使用 ./nginx.conf
docker compose up -d
```

### Let's Encrypt 集成 (可选)
```bash
# 配置 certbot
docker run -it --rm \
  -v ./ssl:/etc/letsencrypt \
  certbot/certbot certonly \
  --standalone \
  -d your-domain.com
```

## 故障排除

### Nginx 无法启动
```bash
# 检查配置语法
docker compose run --rm nginx nginx -t

# 查看详细日志
docker compose logs nginx
```

### 前端无法加载
```bash
# 检查 Board 服务
docker compose logs athelix-board

# 确认网络连接
docker compose exec nginx ping athelix-board
```

### API 超时
```bash
# 增加代理超时 (修改 nginx.conf)
proxy_read_timeout 60s;
proxy_connect_timeout 60s;

# 重启
docker compose restart nginx
```

### 清理数据（重置）
```bash
# 停止并删除所有卷（谨慎！）
docker compose down -v

# 重新启动（新环境）
docker compose up -d
```

## 环境变量

在 `.env` 文件中配置：

```env
# Nginx
NGINX_PORT=80
NGINX_SSL_PORT=443
NGINX_HOST=localhost

# API
RUST_LOG=info
RUST_BACKTRACE=1
DATABASE_URL=

# 可选
REDIS_URL=
```

## 性能优化

### Nginx 缓存策略
- **静态资源** (JS/CSS/images): 1年缓存，不变版本号
- **HTML**: 不缓存，每次验证
- **API 响应**: 由后端通过 Cache-Control 头控制

### Gzip 压缩
- 启用 gzip，压缩级别 6
- 对所有文本类型生效
- 减少带宽 ~70%

### 连接优化
- HTTP/2 支持 (HTTPS)
- Keep-Alive 复用
- TCP 优化 (tcp_nopush, tcp_nodelay)

## 安全考虑

### 默认安全头
```
Strict-Transport-Security: max-age=31536000
X-Frame-Options: SAMEORIGIN
X-Content-Type-Options: nosniff
X-XSS-Protection: 1; mode=block
```

### 速率限制 (高级配置)
- API: 10 req/s (burst 20)
- UI: 30 req/s (burst 50)

### CORS
- 前端 nginx 配置跨域头
- 可选：后端 Axum 也配置 CORS

## 升级步骤

```bash
# 拉取最新代码
git pull

# 重新构建镜像
docker compose build --no-cache

# 不中断升级（推荐）
docker compose up -d

# 完整重建（需要停机）
docker compose down
docker compose up -d
```

## 监控和日志

### 健康检查
- Nginx: `nginx -t` 每 30 秒
- API: GET `/api/health` 每 30 秒
- Board: HTTP 200 每 30 秒

### 查看实时日志
```bash
# 所有服务
docker compose logs -f

# 特定服务
docker compose logs -f athelix-api
docker compose logs -f nginx
docker compose logs -f athelix-board
```

### 性能指标
查看 Nginx access.log，包含：
- `rt`: 请求总耗时
- `uct`: 上游连接耗时
- `urt`: 上游响应耗时

## 备份和恢复

### 备份数据
```bash
# 导出所有卷
docker run --rm \
  -v athelix-data:/data \
  -v $(pwd)/backup:/backup \
  alpine tar czf /backup/athelix-data.tar.gz -C /data .
```

### 恢复数据
```bash
# 导入卷
docker run --rm \
  -v athelix-data:/data \
  -v $(pwd)/backup:/backup \
  alpine tar xzf /backup/athelix-data.tar.gz -C /data
```

## 相关文档

- [Nginx 官方文档](https://nginx.org/en/docs/)
- [Docker Compose 文档](https://docs.docker.com/compose/)
- [Rust Axum 文档](https://docs.rs/axum/latest/axum/)
- [Vue 3 文档](https://vuejs.org/)
