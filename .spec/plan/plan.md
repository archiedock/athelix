# Athelix · 一个人的 AI 团队工作流引擎

> 版本: v2.0 | 创建: 2026-03-10 | 作者: Archie + Atlas 🧭
> 开源协议: MIT | 状态: 规划中

---

## 项目定位

一套**开箱即用的 AI 增强个人敏捷开发工作流引擎**，覆盖从需求录入到代码交付的完整闭环。一个人 = 一个高效小团队。

### 核心特性
- 🦀 **Rust 驱动** — 后端引擎 + CLI 全部 Rust，极致性能与安全
- 📦 **npm 全局安装** — `npx athelix init` 或 `npm i -g athelix`，跨平台开箱即用
- 🐳 **Docker 一键部署** — `docker-compose up -d`，5 分钟跑起来
- 🤖 **AI Skills 插件化** — 12 个内置 Skill，YAML 声明 + 脚本扩展
- 📋 **看板 + 文件双存储** — 数据永远在你手里，可移植到任何服务器
- 📐 **方案驱动开发** — 先设计、再评审、后编码，三道质量关卡
- 🔄 **完整闭环** — 录入 → 规划 → 设计 → 评审 → 编码 → 测试 → 审查 → 部署 → 回顾

---

## 技术栈

| 层级 | 技术 | 说明 |
|------|------|------|
| 后端引擎 | **Rust** + Axum | 状态机、REST API、事件总线 |
| 数据库 | **SQLite** (默认) / PostgreSQL | SQLx 驱动，零配置启动 |
| CLI | **Rust** + Clap | 编译为原生二进制，通过 npm 分发 |
| 看板 UI | **Vue 3** + Vite | 7 列看板 + 方案展示 + 度量仪表盘 |
| AI Skills | **YAML 声明 + 脚本** | 支持 Shell / Python / Node.js 脚本 |
| 分发 | **npm** (多平台二进制) | 参考 turbo / biome 分发模式 |
| 部署 | **Docker Compose** | 引擎 + 看板 + DB + Nginx 一键编排 |

---

## npm 分发架构

采用平台特定二进制包模式（参考 Turbopack / Biome）：

```
npm packages:
├── athelix                            # 主包（入口 + 平台检测）
│   ├── package.json                   # optionalDependencies 引用各平台包
│   ├── bin/athelix                    # 入口脚本：检测平台 → 调用对应二进制
│   └── README.md
│
├── @athelix/cli-linux-x64             # Linux x86_64 二进制
├── @athelix/cli-linux-arm64           # Linux aarch64 二进制
├── @athelix/cli-darwin-x64            # macOS x86_64 二进制
├── @athelix/cli-darwin-arm64          # macOS Apple Silicon 二进制
├── @athelix/cli-win32-x64             # Windows x86_64 二进制
└── @athelix/cli-win32-arm64           # Windows ARM64 二进制
```

**安装方式：**
```bash
# 全局安装
npm install -g athelix

# 直接运行（不安装）
npx athelix init
npx athelix task add "实现用户登录"

# 项目本地安装
npm install --save-dev athelix
```

**CI 发布流程：**
```yaml
# .github/workflows/release.yml
# 1. cargo build --release --target <triple>  → 各平台编译
# 2. 打包到 @athelix/cli-{os}-{arch} npm 包
# 3. npm publish 所有平台包 + 主包
```

---

## 工程结构

```
athelix/
│
├── README.md                          # 项目说明 & Quick Start
├── README_zh.md                       # 中文文档
├── LICENSE                            # MIT License
├── CONTRIBUTING.md                    # 贡献指南
├── CHANGELOG.md                       # 版本变更记录
├── Makefile                           # 常用命令快捷入口
├── docker-compose.yml                 # 一键编排所有服务
├── docker-compose.dev.yml             # 开发环境覆盖配置
├── .env.example                       # 环境变量模板
├── .gitignore
│
├── Cargo.toml                         # Rust workspace 根配置
├── Cargo.lock
│
├── crates/                            # ═══ Rust Workspace ═══
│   │
│   ├── athelix-core/                  # 核心引擎 crate
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs                 # 引擎库入口
│   │       ├── engine/
│   │       │   ├── mod.rs
│   │       │   ├── state_machine.rs   # 任务状态机
│   │       │   ├── workflow.rs        # 工作流编排 & 触发器
│   │       │   └── events.rs          # 事件总线（状态变更通知）
│   │       ├── models/
│   │       │   ├── mod.rs
│   │       │   ├── task.rs            # 任务模型（含 design 字段）
│   │       │   ├── sprint.rs          # Sprint 模型
│   │       │   ├── design.rs          # 技术方案模型
│   │       │   └── review.rs          # 评审记录模型
│   │       ├── storage/
│   │       │   ├── mod.rs
│   │       │   ├── sqlite.rs          # SQLite 实现（默认）
│   │       │   ├── postgres.rs        # PostgreSQL 实现（可选）
│   │       │   └── yaml_store.rs      # YAML 文件存储
│   │       └── sync/
│   │           ├── mod.rs
│   │           ├── yaml_sync.rs       # tasks/*.yaml ↔ DB 双向同步
│   │           ├── github_sync.rs     # GitHub Issues ↔ 任务同步
│   │           └── file_watcher.rs    # 文件变更监听 (notify crate)
│   │
│   ├── athelix-api/                   # REST API crate
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── lib.rs
│   │       ├── server.rs              # Axum 主入口
│   │       ├── routes/
│   │       │   ├── mod.rs
│   │       │   ├── tasks.rs           # /api/tasks CRUD
│   │       │   ├── sprints.rs         # /api/sprints 管理
│   │       │   ├── designs.rs         # /api/designs 方案管理
│   │       │   ├── reviews.rs         # /api/reviews 评审管理
│   │       │   ├── board.rs           # /api/board 看板状态
│   │       │   └── webhooks.rs        # /api/webhooks GitHub 等回调
│   │       └── middleware/
│   │           ├── mod.rs
│   │           ├── auth.rs            # 认证（可选，个人可关闭）
│   │           └── cors.rs
│   │
│   ├── athelix-cli/                   # CLI crate → 编译为 athelix 二进制
│   │   ├── Cargo.toml
│   │   └── src/
│   │       ├── main.rs                # CLI 主入口
│   │       ├── commands/
│   │       │   ├── mod.rs
│   │       │   ├── init.rs            # athelix init
│   │       │   ├── task.rs            # athelix task add/list/move/done
│   │       │   ├── sprint.rs          # athelix sprint start/end/status
│   │       │   ├── design.rs          # athelix design create/review/approve
│   │       │   ├── board.rs           # athelix board show/open
│   │       │   ├── skill.rs           # athelix skill list/enable/disable/run
│   │       │   ├── deploy.rs          # athelix deploy/backup/restore
│   │       │   └── server.rs          # athelix serve (启动 API 服务)
│   │       ├── output/
│   │       │   ├── mod.rs
│   │       │   ├── table.rs           # 终端表格输出
│   │       │   └── board.rs           # 终端看板渲染
│   │       └── config.rs              # CLI 配置管理
│   │
│   └── athelix-skills/                # Skills 运行时 crate
│       ├── Cargo.toml
│       └── src/
│           ├── lib.rs
│           ├── loader.rs              # Skill YAML 加载 & 校验
│           ├── runner.rs              # Skill 脚本执行器 (子进程)
│           ├── registry.rs            # Skill 注册 & 发现
│           ├── context.rs             # Skill 执行上下文
│           └── hooks.rs               # 生命周期钩子定义
│
├── npm/                               # ═══ npm 分发包 ═══
│   ├── athelix/                       # 主包
│   │   ├── package.json
│   │   ├── bin/athelix.js             # 平台检测 + 二进制调用
│   │   └── README.md
│   ├── cli-linux-x64/
│   │   └── package.json
│   ├── cli-linux-arm64/
│   │   └── package.json
│   ├── cli-darwin-x64/
│   │   └── package.json
│   ├── cli-darwin-arm64/
│   │   └── package.json
│   ├── cli-win32-x64/
│   │   └── package.json
│   └── cli-win32-arm64/
│       └── package.json
│
├── board/                             # ═══ 看板 Web UI ═══
│   ├── src/
│   │   ├── App.vue                    # 主应用
│   │   ├── components/
│   │   │   ├── Board.vue              # 看板主视图
│   │   │   ├── Column.vue             # 看板列
│   │   │   ├── TaskCard.vue           # 任务卡片（含方案展示）
│   │   │   ├── DesignPanel.vue        # 技术方案详情面板
│   │   │   ├── ReviewTimeline.vue     # 评审时间线
│   │   │   ├── SprintView.vue         # Sprint 视图
│   │   │   ├── FlowChart.vue          # 工作流程图
│   │   │   └── Metrics.vue            # 度量仪表盘
│   │   ├── stores/                    # Pinia 状态管理
│   │   └── api/                       # API 客户端
│   ├── package.json
│   ├── vite.config.ts
│   ├── Dockerfile
│   └── nginx.conf                     # 前端 nginx 配置
│
├── skills/                            # ═══ AI Skills 插件（YAML + 脚本） ═══
│   ├── README.md                      # Skills 开发指南
│   │
│   ├── task-manager/                  # 📥 任务管理
│   │   ├── skill.yaml                 # Skill 元数据 & 配置
│   │   ├── handler.sh                 # Shell 脚本入口
│   │   └── parsers/
│   │       ├── natural_language.py    # 自然语言 → 结构化任务
│   │       ├── document.py            # 文档拆解
│   │       └── github.py              # GitHub Issues 解析
│   │
│   ├── solution-designer/             # 📐 方案设计
│   │   ├── skill.yaml
│   │   ├── handler.py                 # Python 脚本（调用 AI API）
│   │   └── templates/
│   │       ├── feature-design.md
│   │       ├── api-spec.md
│   │       └── architecture.md
│   │
│   ├── design-reviewer/               # 🔍 方案评审
│   │   ├── skill.yaml
│   │   ├── handler.py
│   │   └── checklists/
│   │       ├── api-review.yaml
│   │       ├── arch-review.yaml
│   │       └── security-review.yaml
│   │
│   ├── test-gen/                      # 🧪 测试生成
│   │   ├── skill.yaml
│   │   └── handler.py
│   │
│   ├── test-runner/                   # ▶️ 测试执行
│   │   ├── skill.yaml
│   │   └── handler.sh
│   │
│   ├── coverage-guard/                # 📊 覆盖率守卫
│   │   ├── skill.yaml
│   │   └── handler.sh
│   │
│   ├── pr-reviewer/                   # 🔍 PR 审查
│   │   ├── skill.yaml
│   │   └── handler.py
│   │
│   ├── changelog-gen/                 # 📝 变更日志
│   │   ├── skill.yaml
│   │   └── handler.sh
│   │
│   ├── standup-logger/                # 📋 站会记录
│   │   ├── skill.yaml
│   │   └── handler.py
│   │
│   ├── sprint-planner/                # 🗓 Sprint 规划
│   │   ├── skill.yaml
│   │   └── handler.py
│   │
│   ├── retro-helper/                  # 🔄 回顾助手
│   │   ├── skill.yaml
│   │   └── handler.py
│   │
│   └── dependency-audit/              # 🔒 依赖审计
│       ├── skill.yaml
│       └── handler.sh
│
├── scripts/                           # ═══ 运维脚本 ═══
│   ├── deploy.sh                      # 一键部署（全新服务器）
│   ├── upgrade.sh                     # 版本升级
│   ├── backup.sh                      # 数据备份（DB + YAML + design docs）
│   ├── restore.sh                     # 数据恢复
│   ├── migrate.sh                     # 跨服务器迁移
│   └── healthcheck.sh                # 健康检查
│
├── config/                            # ═══ 配置 ═══
│   ├── default.yaml                   # 默认配置
│   ├── board.yaml                     # 看板配置（列定义、卡片字段）
│   ├── workflow.yaml                  # 工作流配置（状态流转规则）
│   ├── skills.yaml                    # Skills 启用/配置
│   └── notifications.yaml            # 通知配置（Telegram/Slack/etc）
│
├── templates/                         # ═══ 项目模板 ═══
│   ├── design/
│   │   ├── feature-design.md
│   │   ├── api-spec.md
│   │   └── refactor-plan.md
│   ├── tasks/
│   │   └── sprint-template.yaml
│   ├── github/
│   │   ├── ISSUE_TEMPLATE/
│   │   └── PULL_REQUEST_TEMPLATE.md
│   └── adr/
│       └── 000-template.md
│
├── data/                              # ═══ 运行时数据（Git 跟踪） ═══
│   ├── tasks/
│   │   └── .gitkeep
│   ├── design/
│   │   └── .gitkeep
│   └── retrospectives/
│       └── .gitkeep
│
├── docs/                              # ═══ 文档 ═══
│   ├── guide/
│   │   ├── quickstart.md
│   │   ├── configuration.md
│   │   ├── workflow.md
│   │   └── skills.md
│   ├── development/
│   │   ├── architecture.md
│   │   ├── skill-development.md
│   │   ├── api-reference.md
│   │   └── contributing.md
│   └── adr/
│       └── 001-yaml-as-source-of-truth.md
│
└── examples/
    ├── solo-developer/
    ├── side-project/
    └── freelancer/
```

---

## 阶段规划

### Phase 1 · 开源工程骨架（Week 1–2）
- [ ] 初始化 GitHub 仓库，配置 CI/CD（GitHub Actions 多平台编译）
- [ ] 搭建 Rust workspace：athelix-core + athelix-api + athelix-cli + athelix-skills
- [ ] 实现核心状态机 + 事件总线
- [ ] Axum REST API 骨架（tasks CRUD + board 端点）
- [ ] CLI 基础框架（`athelix init`, `athelix task`, `athelix board show`）
- [ ] npm 分发包结构 + CI 自动发布
- [ ] 搭建 board/ 骨架：Vue3 + 看板基础视图
- [ ] docker-compose.yml + 多阶段 Dockerfile
- [ ] README + Quick Start 文档

### Phase 2 · 核心 Skills 开发（Week 2–4）
- [ ] Skills 运行时：YAML 加载 + 脚本执行器 + 事件订阅
- [ ] `task-manager` — 多入口任务导入 + YAML ↔ DB 同步
- [ ] `solution-designer` — AI 技术方案生成
- [ ] `design-reviewer` — 方案评审 + 检查清单
- [ ] `test-gen` — 自动测试生成
- [ ] `pr-reviewer` — PR 代码审查
- [ ] `standup-logger` — 每日站会摘要

### Phase 3 · 看板增强 + 更多 Skills（Month 2）
- [ ] 看板：技术方案卡片展示 + 评审时间线
- [ ] 看板：度量仪表盘（Lead Time / Cycle Time / 完成率）
- [ ] `sprint-planner` + `retro-helper` + `changelog-gen`
- [ ] `test-runner` + `coverage-guard` + `dependency-audit`
- [ ] GitHub Issues 双向同步

### Phase 4 · 社区 & 生态（Month 3+）
- [ ] Skill 市场（支持社区贡献 Skill）
- [ ] 更多看板主题 & 自定义字段
- [ ] 多人协作模式（可选）
- [ ] 国际化（i18n）
- [ ] Gitea / GitLab 适配

---

## 可移植性设计

- **Rust 单二进制**：一个 `athelix` 搞定 CLI + API 服务
- **npm 跨平台分发**：`npm i -g athelix`，Windows / macOS / Linux 全覆盖
- **所有服务 Docker 化**：`docker-compose up -d` 即完成部署
- **双存储**：SQLite（默认零配置）或 PostgreSQL（可选扩展）
- **数据即代码**：`data/tasks/` + `data/design/` 全部 Git 版本控制
- **配置即代码**：`config/*.yaml` 统一管理，`.env` 管环境变量
- **一键迁移**：`athelix backup` → 拷贝到新服务器 → `athelix restore` → 完成

---

## 敏捷工作流中的 AI 工具角色定位

### 三层协作架构

Athelix 采用**分层责任制**，让 AI 工具在敏捷工作流中各司其职，避免单点失败：

| 层级 | 工具 | 核心职责 | 特点 |
|------|------|---------|------|
| **战略层** | Claude（通过 OpenClaw 协调） | 需求分析、方案设计、质量评审、风险判断 | 深度思考、做关键决策 |
| **执行层** | Codex（代码编程Agent） | 代码实现、自动测试、重构、脚本编写 | 高效编码、处理细节 |
| **编排层** | OpenClaw（事件驱动引擎） | 状态流转、事件触发、Skill 调度、heartbeat 监控 | 自动化协调、持续监控 |

**核心优势**：
- Claude 不写代码 → 专注战略决策，避免代码质量问题
- Codex 不做架构 → 高效执行已定方案，避免偏离设计
- OpenClaw 不做业务判断 → 纯粹的自动化编排，提高稳定性

---

### 敏捷阶段与 AI 工具矩阵

| 阶段 | 人类活动 | Claude 责任 | Codex 责任 | OpenClaw 编排 |
|------|---------|-----------|----------|--------------|
| **Requirements** | PO 记录需求 | 需求分析、验收标准补全、风险识别 | 结构化输入模板、任务初始化 | 监听新任务、调用 task-manager |
| **Planning** | PO 规划 Sprint | 任务拆解、优先级建议、依赖分析 | 生成任务列表、里程碑草稿 | 触发 sprint-planner、更新看板 |
| **Design** | Dev 编写方案 | 主导方案设计、技术权衡、输出决策 | 生成接口草案、原型代码 | 触发 solution-designer、归档设计 |
| **Design Review** | Dev 评审方案 | 执行方案评审、质量门禁 | 补充技术验证材料 | 调用 design-reviewer、记录评审 |
| **Code** | Dev 编码 | 检查实现是否偏离方案 | **主力编码、重构、自动化实现** | 监听开发状态、调度 Skill |
| **Test** | QA/Dev 测试 | 定义测试门槛、质量标准 | 编写执行测试、修复失败项 | 触发 test-gen/test-runner/coverage-guard |
| **Code Review** | Dev 审查 PR | 高层审查、风险判断、准入决策 | 处理 review 问题、补充修复 | 调用 pr-reviewer、汇总结论 |
| **Deploy** | DevOps 发布 | 发布条件确认、上线风险评估 | 构建、打包、部署自动化 | 触发部署事件、记录版本 |
| **Retrospective** | 团队回顾 | 总结得失、流程改进建议 | 整理指标、日志、测试数据 | 调用 retro-helper、standup-logger |

---

### 工作流示例

#### 示例 1：功能从设计到实现（GitHub Issues 同步）

```
1. PO 需求：「增加 GitHub Issues 双向同步」
   ↓
2. OpenClaw 捕获新任务，调用 task-manager 建立卡片
   ↓
3. Claude 分析需求边界：
   - 同步方向（单向/双向）
   - 冲突策略（字段冲突如何解决）
   - 认证方式（Token/OAuth）
   - 失败重试机制
   ↓
4. OpenClaw 触发 solution-designer 生成方案草稿
   ↓
5. Claude 评审定稿方案，补充约束与验收标准
   ↓
6. 任务流转到 Code
   ↓
7. Codex 根据方案实现：
   - 同步 API 接口
   - 冲突检测与解决模块
   - 重试逻辑（幂等性）
   - 对应测试（单元、集成）
   ↓
8. OpenClaw 调用 test-runner + coverage-guard
   ↓
9. Claude 对照原方案审查：
   - 实现是否偏离设计
   - 质量风险
   ↓
10. 人类确认 → 进入发布
```

#### 示例 2：代码评审工作流

```
1. Codex 完成实现，提交 PR/patch
   ↓
2. OpenClaw 监听 review_requested 事件
   ↓
3. 自动调用 pr-reviewer：
   - 风险点识别（未捕获异常、并发问题）
   - 代码异味（复杂度、重复）
   - 测试缺口（覆盖率）
   - 设计偏离
   ↓
4. Claude 进行高层审查：
   - 是否符合原始设计
   - 是否引入架构债务
   - 是否缺少边界条件处理
   ↓
5. Developer 根据反馈修改代码
   ↓
6. OpenClaw 再次触发回归测试
   ↓
7. 满足门禁 → 流转到 Deploy
```

#### 示例 3：测试与发布工作流

```
1. 任务进入 Test
   ↓
2. OpenClaw 调用 test-gen 生成测试建议
   ↓
3. Codex 编写 / 补齐：
   - 单元测试（业务逻辑正确性）
   - 集成测试（API 交互）
   - 回归测试（防止新 bug）
   ↓
4. OpenClaw 调用 test-runner、coverage-guard、dependency-audit
   ↓
5. Claude 判断：
   - 覆盖率达标（≥80%）
   - 是否存在高风险区域
   - 是否满足发布条件
   ↓
6. 人类确认发布时间与回滚策略
   ↓
7. OpenClaw 触发部署、记录版本
   ↓
8. 发布完成后调用 changelog-gen + retro-helper
```

---

### Skill 映射与敏捷阶段

| 阶段 | 主要 Skill | 作用 |
|------|-----------|------|
| Requirements | `task-manager` | 多入口任务录入、需求结构化、源同步 |
| Planning | `sprint-planner` | Sprint 规划、任务拆分、优先级编排 |
| Design | `solution-designer` | 输出技术方案、接口草案、实现路径 |
| Design Review | `design-reviewer` | 设计评审、检查清单、风险识别 |
| Code | 编码脚本 Skill | 推进任务状态、自动化实现 |
| Test | `test-gen` + `test-runner` + `coverage-guard` + `dependency-audit` | 测试生成、执行、覆盖率、依赖检查 |
| Code Review | `pr-reviewer` | PR 审查、问题分类、风险提示 |
| Deploy | `changelog-gen` + 部署脚本 Skill | 发布说明、部署自动化、版本记录 |
| Retrospective | `retro-helper` + `standup-logger` | 回顾总结、日报周报、改进项沉淀 |

---

### 增强版 workflow.yaml 示例

```yaml
workflow:
  name: agile-ai-loop
  description: "Claude 负责战略决策，Codex 负责实现执行，OpenClaw 负责状态编排"

states:
  - id: requirements
    label: Requirements
    owner: human_po
    ai_responsibility:
      claude: "需求分析、验收标准补全、风险识别"
      codex: "结构化输入模板、任务初始化脚本"
      openclaw: "监听新任务事件，调用 task-manager"

  - id: planning
    label: Planning
    owner: human_po
    ai_responsibility:
      claude: "任务拆解、优先级建议、依赖分析"
      codex: "生成任务列表、里程碑草稿"
      openclaw: "触发 sprint-planner，更新看板"

  - id: design
    label: Design
    owner: human_dev
    ai_responsibility:
      claude: "主导方案设计、技术权衡、输出决策"
      codex: "生成接口草案、原型代码、脚手架"
      openclaw: "触发 solution-designer，归档设计文档"

  - id: design_review
    label: Design Review
    owner: human_dev
    ai_responsibility:
      claude: "执行方案评审与质量门禁"
      codex: "补充技术验证材料"
      openclaw: "调用 design-reviewer，沉淀 review 记录"

  - id: code
    label: Code
    owner: human_dev
    ai_responsibility:
      claude: "检查实现是否偏离方案"
      codex: "主力编码、重构、脚本与自动化实现"
      openclaw: "监听开发状态，调度实现阶段 Skill"

  - id: test
    label: Test
    owner: human_dev
    ai_responsibility:
      claude: "定义测试门槛与质量标准"
      codex: "编写并执行测试，修复失败项"
      openclaw: "触发 test-gen、test-runner、coverage-guard"

  - id: review
    label: Code Review
    owner: human_dev
    ai_responsibility:
      claude: "高层审查、风险判断、是否准入"
      codex: "处理 review 问题、补充修复"
      openclaw: "调用 pr-reviewer，汇总审查结论"

  - id: deploy
    label: Deploy
    owner: human_devops
    ai_responsibility:
      claude: "发布条件确认、上线风险评估"
      codex: "构建、打包、部署自动化执行"
      openclaw: "触发部署事件、记录版本状态"

  - id: retrospective
    label: Retrospective
    owner: human_po
    ai_responsibility:
      claude: "总结得失、提出流程改进建议"
      codex: "整理指标、日志、测试与交付数据"
      openclaw: "调用 retro-helper、standup-logger、changelog-gen"

transitions:
  - from: requirements
    to: planning
    trigger: "task_clarified"
    gates:
      - type: manual_approval

  - from: planning
    to: design
    trigger: "sprint_committed"

  - from: design
    to: design_review
    trigger: "design_ready"

  - from: design_review
    to: code
    trigger: "design_approved"
    gates:
      - type: manual_approval

  - from: code
    to: test
    trigger: "implementation_done"

  - from: test
    to: review
    trigger: "quality_gate_passed"
    gates:
      - type: coverage_threshold
        value: 80

  - from: review
    to: deploy
    trigger: "review_approved"
    gates:
      - type: manual_approval

  - from: deploy
    to: retrospective
    trigger: "release_finished"

heartbeat:
  enabled: true
  interval_minutes: 30
  checks:
    - "检查卡住超过 24h 的任务"
    - "在测试失败时自动提醒"
    - "在发布后自动生成 changelog 与回顾草稿"
```

---

### 核心设计原则

#### 1. **决策 vs. 执行的清晰分离**

- **Claude 做决策**：需求拆解、方案设计、质量评审。需要「理解上下文、权衡 trade-off、承担责任」
- **Codex 做执行**：代码实现、脚本自动化。「给定方案，快速实现」
- **不混淆**：Claude 不必关心实现细节，Codex 不必做架构判断

#### 2. **自动化 vs. 人工审批的平衡**

- **自动化**：状态流转、Skill 调度、heartbeat 监控（OpenClaw 负责）
- **人工审批**：关键质量门禁（需求确认、设计批准、发布确认）
- **结果**：高效与安全的结合

#### 3. **事件驱动 + 定时驱动的双轨制**

- **事件驱动**：任务状态变更时立即触发对应 Skill（快速反应）
- **定时驱动**（Heartbeat + Cron）：定期检查进度、汇总指标、提醒卡点（持续监控）
- **结果**：既响应及时，也防止遗漏

#### 4. **Skill 的可组合性**

- 每个 Skill 独立解决一个问题（单一职责）
- Skills 通过事件与 workflow 状态解耦合
- 新增 Skill 无需修改核心引擎，只需更新 workflow.yaml

---

### 小结

这套角色定位的核心不是"让一个 AI 包办全部"，而是把敏捷流程拆成三层能力：

- **Claude 做判断** → 战略层（分析、设计、决策）
- **Codex 做执行** → 实施层（编码、测试、自动化）
- **OpenClaw 做编排** → 编排层（状态机、事件、调度、监控）

这样才能真正把敏捷流程从"人工维护的看板"升级成"可持续运行的 AI 协作系统"。

---

## 详细架构设计 & Phase 1 执行计划

> **重要提示**: 本节内容已从 `ARCHITECTURE.md` 中分离出来。该文档包含：
> - OpenClaw 的具体编排设计
> - Skill YAML schema 完整规范（包含示例）
> - Phase 1 MVP 范围 & 验收标准
> - 2 周冲刺计划
>
> **请参考 `ARCHITECTURE.md` 以了解执行细节。**

### 关键改进总结

| 改进项 | 原状态 | 新状态 |
|-------|-------|-------|
| AI 通信协议 | ❌ 未定义 | ✅ 子进程 + stdin/stdout JSON 模式 |
| Skill 规范 | ❌ 模糊 | ✅ 完整 YAML schema + 示例 |
| Phase 1 范围 | ❌ 野心太大 | ✅ CLI-first MVP (3 skills, 9 commands) |
| 重复内容 | ❌ 存在 | ✅ 已整理（本文档 + ARCHITECTURE.md) |
| 完成标准 | ❌ 活动清单 | ✅ 8 个可测量的验收标准 |

### Phase 1 最短路径

**目标**：2-3 周内交付一个工作的 CLI + 事件驱动的 Skill 系统

**范围**：
- 3 个核心 Skill（solution-designer、design-reviewer、task-manager）
- 9 个 CLI 命令
- 状态机 + 事件总线 + SQLite 存储
- 终端看板视图

**不在 Phase 1：** REST API、Vue UI、npm 分发、Docker — 留给 Phase 1b/2

---

## 敏捷工作流中的 AI 工具角色定位

### 三层能力分工

Athelix 通过清晰的**三层分工**模式，让 AI 工具在敏捷工作流中各司其职：

| 层级 | 工具 | 职责 | 特点 |
|------|------|------|------|
| **战略层** | Claude（通过 OpenClaw 协调） | 需求分析、方案设计、质量评审、风险判断 | 深度思考、做出关键决策 |
| **执行层** | Codex（代码Agent） | 代码实现、自动重构、测试编写、部署脚本 | 高效编码、处理细节工作 |
| **编排层** | OpenClaw（事件驱动引擎） | 状态机管理、事件触发、Skill 调度、heartbeat 监控 | 自动化流转、持续监控、保证闭环 |

这样的设计避免了"一个 AI 做所有事"的脆弱性，而是通过分层协作保证：
- **Claude 不写代码** → 专注战略决策，避免代码质量问题
- **Codex 不做架构** → 高效执行已定方案，避免偏离设计
- **OpenClaw 不做业务判断** → 纯粹的自动化编排，提高稳定性

### 工作流阶段 × AI 工具矩阵

| 阶段 | 人类活动 | Claude 职责 | Codex 职责 | OpenClaw 职责 |
|------|---------|-----------|----------|--------------|
| **Requirements** | PO 记录需求 | 需求分析、验收标准补全、风险识别 | 需求结构化模板、任务初始化脚本 | 监听新任务事件，调用 task-manager，同步任务源 |
| **Planning** | PO 规划 Sprint | 任务拆解、优先级建议、依赖分析 | 生成任务列表、里程碑草稿 | 触发 sprint-planner，更新看板与状态 |
| **Design** | Dev 编写方案 | 主导方案设计、技术权衡、输出决策 | 生成接口草案、原型代码、脚手架 | 触发 solution-designer，归档设计文档 |
| **Design Review** | Dev 评审方案 | 执行方案评审与质量门禁 | 补充技术验证材料 | 调用 design-reviewer，沉淀 review 记录 |
| **Code** | Dev 编码 | 检查实现是否偏离方案 | **主力编码、重构、脚本与自动化实现** | 监听开发状态，调度实现阶段 Skill |
| **Test** | QA/Dev 测试 | 定义测试门槛与质量标准 | 编写并执行测试，修复失败项 | 触发 test-gen、test-runner、coverage-guard |
| **Code Review** | Dev 审查 PR | 高层审查、风险判断、是否准入 | 处理 review 问题、补充修复 | 调用 pr-reviewer，汇总审查结论 |
| **Deploy** | DevOps 发布 | 发布条件确认、上线风险评估 | 构建、打包、部署自动化执行 | 触发部署事件、记录版本状态 |
| **Retrospective** | 团队回顾 | 总结得失、提出流程改进建议 | 整理指标、日志、测试与交付数据 | 调用 retro-helper、standup-logger、changelog-gen |

### 具体工作流示例

#### 示例 1：功能从设计到实现

1. **PO 提出需求**："增加 GitHub Issues 双向同步能力"
2. **OpenClaw 捕获** 新任务事件，调用 `task-manager` 建立任务卡片
3. **Claude 分析需求边界**：
   - 同步方向（单向/双向）
   - 冲突策略（如何解决字段冲突）
   - 认证方式（Token/OAuth）
   - 失败重试机制（指数退避策略）
4. **OpenClaw 调用** `solution-designer` 生成技术方案草稿
5. **Claude 评审并定稿** 方案，补充约束与验收标准
6. **任务流转到 Code**
7. **Codex 根据方案实现**：
   - API 接口（GET /sync, POST /sync-status）
   - 同步模块（检测变更、应用补丁）
   - 重试逻辑（幂等性、冲突解决）
   - 对应测试（单元测试、集成测试）
8. **OpenClaw 调用** `test-runner` 与 `coverage-guard`
9. **Claude 对照原方案审查** 实现偏差与质量风险
10. **人类确认** 后进入发布流程

#### 示例 2：代码评审工作流

1. **Codex 完成实现** 并提交 PR / patch
2. **OpenClaw 监听到** `review_requested` 事件
3. **调用 pr-reviewer** 自动检查：
   - 风险点（未捕获异常、并发问题）
   - 代码异味（复杂度、重复代码）
   - 测试缺口（被修改函数的覆盖率）
   - 设计偏离（与方案比较）
4. **Claude 进行高层 review**：
   - 是否符合原始设计
   - 是否引入架构债务
   - 是否缺少边界条件处理
5. **Developer 根据 review 结果** 修改代码
6. **OpenClaw 再次触发** 回归测试
7. **满足门禁后** 流转到 Deploy

#### 示例 3：测试与发布工作流

1. **任务进入 Test**
2. **OpenClaw 调用** `test-gen` 生成测试建议
3. **Codex 编写 / 补齐**：
   - 单元测试（业务逻辑的正确性）
   - 集成测试（与 GitHub API 的交互）
   - 回归测试脚本（防止引入新 bug）
4. **OpenClaw 调用** `test-runner`、`coverage-guard`、`dependency-audit`
5. **Claude 判断**：
   - 覆盖率是否达标（≥80%）
   - 是否仍存在高风险区域
   - 是否满足发布条件
6. **人类确认** 发布时间与回滚策略
7. **OpenClaw 触发** 部署状态流转与发布记录
8. **发布完成后** 调用 `changelog-gen` 与 `retro-helper`

### Skill 映射表

| 阶段 | 主要 Skill | 作用 | 触发条件 |
|------|-----------|------|--------|
| **Requirements** | `task-manager` | 多入口任务录入、结构化需求、同步任务源 | 新任务创建、需求更新 |
| **Planning** | `sprint-planner` | Sprint 规划、任务拆分、优先级编排 | Sprint 启动 |
| **Design** | `solution-designer` | 输出技术方案、接口草案、实现路径 | 任务进入 design 状态 |
| **Design Review** | `design-reviewer` | 设计评审、检查清单、风险识别 | design_ready 事件 |
| **Code** | 编码类脚本 Skill | 推进任务状态、驱动实现阶段自动化 | design_approved 事件 |
| **Test** | `test-gen` + `test-runner` + `coverage-guard` + `dependency-audit` | 测试生成、执行、覆盖率与依赖安全检查 | implementation_done 事件 |
| **Code Review** | `pr-reviewer` | PR 审查、问题分类、回归风险提示 | review_requested 事件 |
| **Deploy** | `changelog-gen` + 部署脚本 Skill | 生成发布说明、触发部署与记录版本 | review_approved 事件 |
| **Retrospective** | `retro-helper` + `standup-logger` | 回顾总结、沉淀日报 / 周报 / 改进项 | release_finished 事件 |

### 增强版 workflow.yaml 示例

```yaml
workflow:
  name: agile-ai-loop
  version: "1.0"
  description: Claude 负责战略决策，Codex 负责实现执行，OpenClaw 负责状态编排

states:
  - id: requirements
    label: Requirements
    owner: human_po
    wip_limit: 10
    ai_responsibility:
      claude: "需求分析、验收标准补全、风险识别"
      codex: "需求结构化、初始化脚本"
      openclaw: "监听事件、调用 task-manager、同步源"

  - id: planning
    label: Planning
    owner: human_po
    wip_limit: 5
    ai_responsibility:
      claude: "任务拆解、优先级建议、依赖分析"
      codex: "生成任务列表、里程碑草稿"
      openclaw: "触发 sprint-planner、更新看板"

  - id: design
    label: Design
    owner: human_dev
    wip_limit: 3
    ai_responsibility:
      claude: "主导方案设计、技术权衡、决策输出"
      codex: "生成接口草案、原型代码"
      openclaw: "触发 solution-designer、归档设计文档"

  - id: design_review
    label: Design Review
    owner: human_dev
    wip_limit: 3
    ai_responsibility:
      claude: "执行方案评审与质量门禁"
      codex: "补充技术验证材料"
      openclaw: "调用 design-reviewer、沉淀记录"

  - id: code
    label: Code
    owner: human_dev
    wip_limit: 2
    ai_responsibility:
      claude: "检查实现是否偏离方案"
      codex: "主力编码、重构、脚本与自动化"
      openclaw: "监听状态、调度 Skill"

  - id: test
    label: Test
    owner: human_dev
    wip_limit: 3
    ai_responsibility:
      claude: "定义测试门槛与质量标准"
      codex: "编写并执行测试、修复失败"
      openclaw: "触发 test-gen、test-runner、coverage-guard"

  - id: code_review
    label: Code Review
    owner: human_dev
    wip_limit: 3
    ai_responsibility:
      claude: "高层审查、风险判断、准入决策"
      codex: "处理 review 问题、补充修复"
      openclaw: "调用 pr-reviewer、汇总结论"

  - id: deploy
    label: Deploy
    owner: human_devops
    wip_limit: 1
    ai_responsibility:
      claude: "发布条件确认、上线风险评估"
      codex: "构建、打包、部署自动化"
      openclaw: "触发部署事件、记录版本"

  - id: retrospective
    label: Retrospective
    owner: human_po
    wip_limit: null
    ai_responsibility:
      claude: "总结得失、流程改进建议"
      codex: "整理指标、日志、测试数据"
      openclaw: "调用 retro-helper、standup-logger"

transitions:
  - from: requirements
    to: planning
    trigger: "task_clarified"
    gates:
      - type: manual_approval

  - from: planning
    to: design
    trigger: "sprint_committed"
    gates: []

  - from: design
    to: design_review
    trigger: "design_ready"
    gates: []

  - from: design_review
    to: code
    trigger: "design_approved"
    gates:
      - type: manual_approval

  - from: code
    to: test
    trigger: "implementation_done"
    gates: []

  - from: test
    to: code_review
    trigger: "quality_gate_passed"
    gates:
      - type: coverage_threshold
        value: 80

  - from: code_review
    to: deploy
    trigger: "review_approved"
    gates:
      - type: manual_approval

  - from: deploy
    to: retrospective
    trigger: "release_finished"
    gates: []

scheduled_skills:
  - cron: "0 9 * * *"
    skill: standup-logger
    action: generate_standup
    owner: claude

  - cron: "0 18 * * *"
    skill: pr-reviewer
    action: check_stale_prs
    owner: codex

  - cron: "0 10 * * 1"
    skill: sprint-planner
    action: weekly_planning
    owner: claude

  - cron: "0 10 */14 * *"
    skill: retro-helper
    action: generate_retro
    owner: claude

heartbeat:
  enabled: true
  interval_minutes: 30
  responsibilities:
    - owner: openclaw
      action: "检查卡住超过 24h 的任务，发出警报"
    - owner: openclaw
      action: "在测试失败时自动提醒 dev"
    - owner: openclaw
      action: "在发布后自动生成 changelog 与回顾草稿"
    - owner: claude
      action: "每周一总结本周进度与问题"
```

### 核心设计原则

#### 1. **决策 vs. 执行的清晰分离**

- **Claude 做决策**：需求拆解、方案设计、质量评审。这些需要"理解上下文、权衡 trade-off、承担责任"
- **Codex 做执行**：代码实现、脚本自动化。这些是"给定方案，快速实现"
- **不混淆**：Claude 不必关心实现细节，Codex 不必做架构判断

#### 2. **自动化 vs. 人工审批的平衡**

- **自动化**：状态流转、Skill 调度、heartbeat 监控（OpenClaw 负责）
- **人工审批**：关键的质量门禁（需求确认、设计批准、发布确认）
- **结果**：高效与安全的结合

#### 3. **事件驱动 + 定时驱动的双轨制**

- **事件驱动**：任务状态变更时立即触发对应 Skill（快速反应）
- **定时驱动**（Heartbeat + Cron）：定期检查进度、汇总指标、提醒卡点（持续监控）
- **结果**：既响应及时，也防止遗漏

#### 4. **Skill 的可组合性**

- 每个 Skill 独立解决一个问题（单一职责）
- Skills 通过事件与 workflow 状态解耦合
- 新增 Skill 无需修改核心引擎，只需更新 workflow.yaml

### 小结

这套角色定位的核心不是"让一个 AI 包办全部"，而是把工作流拆成三层能力：

- **Claude 做判断** → 战略层（需求、设计、审查）
- **Codex 做执行** → 实施层（编码、测试、自动化）
- **OpenClaw 做编排** → 编排层（状态机、事件、调度、监控）

这样才能真正把敏捷流程从"人工维护的看板"升级成"可持续运行的 AI 协作系统"。
