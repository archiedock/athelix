# Athelix Phase 2 Plan

> 日期: 2026-03-11
> 依据: `/root/.openclaw/workspace/plan.md` + 当前仓库实现状态
> 阶段定位: 从“可演示的任务看板原型”推进到“可自用的单人 AI 工作流 MVP”

---

## 1. 当前基线判断

### 已完成的基础能力

- Rust workspace 已拆分为 `core` / `api` / `cli` / `skills`
- `Task`、`Sprint`、`DesignDocument`、`ReviewRecord` 等核心模型已有初版结构
- API 已提供任务 CRUD 与看板聚合接口
- Vue 看板可展示列、创建任务、推进任务、删除任务
- 工作流列定义和一版状态机已经存在
- `cargo test` 当前通过，但测试主要覆盖内存态任务 API

### 主要缺口

- 数据仍是 `AppState` 内存存储，服务重启即丢失
- 任务状态流转没有真正受工作流规则和领域约束保护
- `Sprint` / `Design` / `Review` 只有模型，没有存储、API、CLI、前端闭环
- CLI 基本未实现，尚不具备 `init/task/design/sprint/serve` 等真实命令
- Skills runtime 还是空壳，无法加载/发现/执行 skill
- 存在两套状态抽象：`models::TaskStage` 与 `task_state::TaskState`，需要收敛
- 文档描述的目标明显超前于代码现状，第二阶段应先补齐 MVP 主链路，而不是继续铺新概念

### Phase 2 总结论

Phase 2 不应追求完整实现总规划中的全部模块，而应优先打通下面这条主链路：

`任务录入 -> 方案设计 -> 方案评审 -> 开发推进 -> 测试完成 -> 数据可持久化 -> CLI/API/UI 三端可用`

---

## 2. Phase 2 目标

### 核心目标

把 Athelix 做成一个真正能被单人开发者日常使用的“方案驱动开发工作流 MVP”，重点完成：

1. 持久化存储落地
2. 任务工作流约束落地
3. Design / Review / Sprint 三个核心领域闭环
4. CLI 主工作流可用
5. Board UI 从演示态升级到可操作态
6. 为 Phase 3 的 skill 自动化和同步能力留出稳定接口

### 阶段完成标准

满足以下条件即可视为 Phase 2 完成：

- 服务重启后任务、方案、评审、Sprint 数据仍然存在
- 用户可以通过 CLI 或 API 创建任务、附加设计、发起评审、批准后推进状态
- UI 可以查看任务详情、设计与评审状态，而不只是简单卡片推进
- 状态流转受规则保护，不能任意跳列
- 测试覆盖核心领域逻辑与主要 API 路径
- README / QUICKSTART 能指导开发者在本地完整跑通这一套工作流

---

## 3. Phase 2 范围

### 必做范围

#### A. 统一核心领域模型

目标：让 `core` 成为真正的业务源头，而不是散落的数据结构集合。

需要完成：

- 收敛状态模型，明确保留 `TaskStage`，逐步淘汰或重构 `task_state::TaskState`
- 给 `Task` 增加与方案驱动开发一致的字段
  - `design_id`
  - `review_status` 或关联 review 聚合
  - `sprint_id`
  - 可选 `acceptance_criteria`
- 明确阶段规则
  - `Backlog -> Planning -> Design -> Review -> Implementation -> Testing -> Done`
  - 允许的回退只保留必要路径，例如 `Review -> Design`、`Testing -> Implementation`
- 把“状态流转校验”从演示逻辑提升为领域服务
- 统一工作流事件定义，为后续 skill hook 与同步能力准备接口

交付物：

- `athelix-core` 中稳定的任务聚合与状态流转服务
- 领域错误类型与校验规则
- 核心单元测试

#### B. 落地持久化存储

目标：把当前内存态 demo 升级为真实应用。

建议策略：

- Phase 2 只选一种主存储作为默认实现，优先 SQLite
- PostgreSQL 和 YAML 双向同步留到 Phase 3

需要完成：

- 定义 repository / storage trait
- 实现 SQLite schema 与 migration
- 落地以下实体存储
  - tasks
  - designs
  - reviews
  - sprints
  - board metadata（如需要）
- API `AppState` 改为依赖 repository/service，而不是 `RwLock<Vec<Task>>`
- 提供本地开发数据库初始化方式

交付物：

- 可运行 migration
- SQLite 持久化实现
- 重启不丢数据的 API 服务
- 存储集成测试

#### C. 打通 Design / Review / Sprint 主链路

目标：实现总规划里最关键、最有产品区分度的部分。

需要完成：

- Design:
  - 创建设计文档
  - 查看任务关联设计
  - 更新设计摘要/正文/状态
- Review:
  - 对设计发起评审
  - 记录 `pending / approved / changes_requested`
  - Review 结论驱动任务能否进入 `Implementation`
- Sprint:
  - 创建 Sprint
  - 将任务归入 Sprint
  - 查询当前 Sprint 任务和目标

建议约束：

- 没有关联 design 的任务不能从 `Planning` 进入 `Review`
- Review 未 `approved` 的任务不能进入 `Implementation`
- `Done` 前必须先经过 `Testing`

交付物：

- `designs` / `reviews` / `sprints` 的服务层与 API
- 对应请求/响应模型
- 关键规则测试

#### D. 补齐 CLI 的 MVP 命令集

目标：CLI 必须能支撑无 UI 使用。

Phase 2 必做命令：

- `athelix init`
- `athelix serve`
- `athelix task add/list/show/move`
- `athelix design create/show/update`
- `athelix review request/approve/request-changes`
- `athelix sprint create/list/start`
- `athelix board show`

建议实现方式：

- CLI 直接调用本地 API，避免业务重复实现
- 输出先保证可读，不追求复杂 TUI

交付物：

- 基于 `clap` 的可用命令树
- 本地开发和 README 中可复现的 CLI 示例

#### E. 升级 Board UI 为真正的工作台

目标：UI 不只是“拖卡片”，而是 Phase 2 工作流的可视化入口。

需要完成：

- 任务详情抽屉或侧栏
- 展示设计摘要、评审状态、Sprint 信息
- 创建/编辑设计文档
- 发起评审和查看评审时间线
- 状态推进按钮需基于服务端返回的合法动作，而不是前端直接猜下一列
- 明确错误提示和空状态

可以不做复杂拖拽，优先保证规则正确和信息完整。

交付物：

- 任务详情视图
- Design / Review 基础交互
- 与新 API 对齐的状态更新流程

#### F. 完善开发质量基线

目标：让仓库从“能跑”变成“能持续迭代”。

需要完成：

- 为核心领域服务补充单元测试
- 为 API 增加集成测试
- 为前端至少补充 store/API 层测试
- 增加 lint / format / test 的统一命令
- 更新 README、QUICKSTART、INSTALL，去掉与当前实际不符的描述

交付物：

- 稳定 CI 基线
- 与当前能力匹配的项目文档

---

## 4. 明确不纳入 Phase 2 的内容

以下内容保留到 Phase 3 或之后：

- npm 多平台二进制分发
- PostgreSQL 正式支持
- YAML 文件双向同步
- GitHub Issues / Webhook 同步
- 完整 skill marketplace / 12 个内置 skill
- Docker Compose 的生产级部署打磨
- 复杂仪表盘、度量系统、发布/回顾模块
- 多用户认证与权限体系

这些方向都在总规划里，但以当前代码成熟度看，提前推进会导致主链路继续空心化。

---

## 5. 推荐实施顺序

### Milestone 1: Core + Storage

目标：完成统一领域模型与 SQLite 持久化。

包含：

- 收敛状态模型
- repository trait
- SQLite schema/migration
- task/design/review/sprint 持久化
- 领域服务单元测试

验收：

- API 读写全部走持久层
- 重启服务后数据保留
- 非法状态跳转会被拒绝

### Milestone 2: API 主链路闭环

目标：补齐设计、评审、Sprint API，并让任务流转与规则绑定。

包含：

- `/api/tasks`
- `/api/designs`
- `/api/reviews`
- `/api/sprints`
- `/api/board` 聚合增强

验收：

- 可以通过 HTTP 完整执行一次“创建任务 -> 设计 -> 评审 -> 实现 -> 测试 -> 完成”
- API 测试覆盖成功路径和规则失败路径

### Milestone 3: CLI MVP

目标：让终端用户不依赖前端也能完成主工作流。

包含：

- `init`
- `serve`
- task/design/review/sprint/board 基础命令

验收：

- QUICKSTART 中的 CLI 示例全部可执行
- 命令错误码和提示信息可用

### Milestone 4: Board UI 升级

目标：把当前看板升级成可管理设计与评审的工作台。

包含：

- 任务详情面板
- Design / Review 交互
- 规则驱动的状态按钮
- 更完整的加载/报错/空状态

验收：

- 前端可以展示并操作 Phase 2 全部主链路
- 不需要手工刷新即可看到主要状态变化

### Milestone 5: 文档与质量收口

目标：确保项目可以被别人拉起、理解、验证。

包含：

- 文档修订
- Makefile / 脚本统一
- CI 基线
- 发布前自测清单

验收：

- 新开发者按文档可在本地跑通
- `cargo test`、前端测试、lint 全部通过

---

## 6. 建议的目录/模块调整

为避免继续堆 demo 代码，Phase 2 建议同步整理结构：

- `athelix-core`
  - `models/`
  - `services/`
  - `repositories/`
  - `engine/`
- `athelix-api`
  - `routes/tasks.rs`
  - `routes/designs.rs`
  - `routes/reviews.rs`
  - `routes/sprints.rs`
  - `routes/board.rs`
  - `state/` 改为 service container
- `athelix-cli`
  - `commands/task.rs`
  - `commands/design.rs`
  - `commands/review.rs`
  - `commands/sprint.rs`
  - `commands/server.rs`
- `board`
  - `components/task/`
  - `components/design/`
  - `components/review/`
  - `stores/`
  - `api/`

重点不是目录本身，而是把“领域逻辑在 core，传输逻辑在 api，调用体验在 cli/ui”这条边界立住。

---

## 7. 风险与决策点

### 风险 1: 状态模型重复

如果继续同时维护 `TaskStage` 和 `TaskState`，Phase 2 会不断出现语义冲突。该问题必须在 Milestone 1 解决。

### 风险 2: 先做 CLI 还是先做 API

建议先做 API 再做 CLI。当前 CLI 基本为空，若直接在 CLI 里补业务，会制造第二套逻辑。

### 风险 3: 过早做 skills

Skills 是总规划亮点，但当前项目还没有稳定的领域接口与持久层。Phase 2 只需要为 skill 执行预留 hook，不需要急着做完整 runtime。

### 风险 4: 前端过度投入

当前产品价值不在复杂视觉，而在“方案驱动 + 工作流约束”。UI 以信息完整、规则正确、交互清晰为先。

---

## 8. Phase 2 完成后的项目状态

如果本计划执行完成，Athelix 将从当前的“任务看板原型”升级为：

- 有持久化数据层
- 有明确工作流规则
- 有设计与评审闭环
- 有可用 CLI / API / Web UI
- 能支持单人项目的日常方案驱动开发

这时再进入 Phase 3 去做 skills 自动化、外部同步和分发，投入才是有效的。

---

## 9. 一句话版本

Phase 2 的唯一重点不是“做更多模块”，而是把 Athelix 的核心产品承诺真正落地：**先设计、再评审、后实现，并且全流程可保存、可操作、可验证。**
