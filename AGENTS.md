# AGENTS.md

> 本文件为 AI 编码代理（Claude Code / Codex / Cursor 等）提供项目上下文与工作规范。
> 项目：**richeng**（日程）— 本地优先、离线可用、极简的桌面日程管理工具。
> 权威文档：产品需求见 `research.md`，技术设计见 `TECH_DESIGN.md`。本文件与二者冲突时，以 PRD/技术设计为准。

---

## 1. 项目速览

richeng 是一款桌面端个人日程管理工具，核心理念 **"数据在本地、体验够极简、离线照样用"**。

- **技术栈**：Tauri 2.x（Rust 后端）+ Vue 3 + TypeScript + SQLite。
- **不是什么**：不是团队协作平台、不是云服务、不是大而全的项目管理工具。
- **核心闭环（MVP）**：记录 → 查看 → 提醒。做不到这三样，其余都是空中楼阁。

### 三条不可动摇的产品红线

1. **本地优先**：数据默认不出本机。MVP 阶段**零外联网络请求**——断网必须能完整使用。任何联网功能都是可选增强项，且需用户显式开启。
2. **极简克制**：默认视图零干扰。高级功能藏二级入口，不给新用户压力。加功能前先问"这会不会破坏极简"。
3. **快**：核心操作 ≤ 3 步、响应 < 200ms、冷启动 < 2 秒。

---

## 2. 目录结构约定

```
richeng/
├── src-tauri/          # Rust 后端
│   └── src/
│       ├── commands/   # IPC 命令（#[tauri::command]，前端可调用）
│       ├── services/   # 业务逻辑（RRULE 展开、提醒调度、ics 解析）
│       ├── models/     # 数据模型 + DTO
│       ├── db/         # 连接管理 + migrations/ + repository
│       └── tray.rs     # 系统托盘
├── src/                # Vue 3 前端
│   ├── stores/         # Pinia 状态（events/todos/settings/ui/focus）
│   ├── views/          # 页面（TodayView/DayView/WeekView/MonthView/...）
│   ├── components/     # 组件（calendar/event/todo/common/focus）
│   ├── composables/    # 组合式函数（useEvents/useTauri/useShortcuts/useTheme）
│   ├── utils/          # date.ts / rrule.ts / constants.ts
│   └── types/          # TS 类型定义
├── research.md         # PRD（产品需求，权威）
├── TECH_DESIGN.md      # 技术设计（架构，权威）
└── AGENTS.md           # 本文件
```

**新增文件时严格遵循此分层。** 不要把业务逻辑塞进 `commands/`（那里只做参数校验 + 调用 service）；不要在 Vue 组件里直接写 `invoke()`（走 `composables/useTauri.ts` 封装）。

---

## 3. 架构分层铁律

### 后端（Rust）
```
commands/  →  只做：参数校验、调用 service、序列化返回。不写业务逻辑。
services/  →  业务逻辑核心。RRULE 展开、提醒调度、导入导出都在这。
db/        →  数据访问。参数化查询，禁止字符串拼 SQL。
models/    →  数据结构 + DTO。Event / EventInstance / CreateEventDto 等。
```

### 前端（Vue）
```
views/       →  页面级组件，组合 components。
components/  →  可复用 UI，通过 props/emit 通信，不直接调后端。
stores/      →  Pinia，唯一的状态来源。组件通过 store 读写数据。
composables/ →  逻辑复用。所有 invoke() 调用统一走 useTauri.ts。
```

**数据流向：** 组件 → composable/store → `invoke()` → Rust command → service → db。反方向的后端推送（如提醒触发）走 Tauri event（`emit`/`listen`）。

---

## 4. 关键技术约束（踩坑预警）

这几条来自技术设计的核心决策，**违反会导致返工**：

1. **时间一律 UTC 存储、本地展示**。数据库所有时间列是 ISO 8601 UTC。前端展示时才转本地时区。绝不在数据库里存本地时间——夏令时和跨时区会让你血债累累。

2. **重复日程只存母事件 + RRULE 字符串，不预生成实例**。查询时按视图窗口（周视图只展一周）按需展开。单实例修改用 `parent_id` 关联 + 母事件加 EXDATE。RRULE 遵循 RFC 5545，保证 `.ics` 能跟 Google/Outlook 互通。

3. **MVP 的 RRULE 只支持子集**：FREQ、INTERVAL、BYDAY、BYMONTHDAY、COUNT、UNTIL。别一上来啃全套 RFC 5545。边界用例（2月29日、DST 切换、COUNT/UNTIL）必须有测试。

4. **提醒调度器是后台线程**，用户关窗后靠托盘进程存活。每 30 秒轮询 `reminders` 表，内存优先队列精确触发。启动时必须补发过期未触发的提醒。**"关了窗也不能漏提醒"是硬指标。**

5. **软删除**：`events`/`todos` 用 `deleted_at`，不物理删除（支持撤销/回收站）。查询默认过滤 `deleted_at IS NULL`。

6. **ID 用 UUID v4**，权威生成在后端（Rust `uuid` crate）。避免未来多设备同步 ID 冲突。

7. **SQLite 开 WAL 模式 + `foreign_keys=ON`**。写操作事务包裹。单写入连接互斥锁，读写分离。

8. **SQL 参数化查询**，禁止拼接。rusqlite 的 `?` 占位符是唯一正确姿势。

---

## 5. 开发命令

```bash
# 安装依赖
npm install

# 开发模式（热重载，前后端一起起）
npm run tauri dev

# 生产打包
npm run tauri build

# 前端单元测试
npm run test          # Vitest

# 后端测试
cd src-tauri && cargo test

# Lint / 格式化
npm run lint          # ESLint (@antfu/eslint-config)
cd src-tauri && cargo clippy && cargo fmt

# 依赖安全审计
cd src-tauri && cargo audit
npm audit
```

**提交前必须过：** 前端 `npm run lint` + `npm run test`，后端 `cargo clippy`（pedantic 无警告）+ `cargo test`。

---

## 6. 编码规范

### 通用
- **TypeScript strict 模式**，不允许 `any` 逃逸（确需时写注释说明）。
- **Rust clippy pedantic**，无警告。
- 中文注释可用（本项目面向中文用户/开发者），但公共 API 用英文命名。
- 函数短小单一职责。一个函数干一件事。

### 命名
- Rust：`snake_case` 函数/变量，`PascalCase` 类型，`SCREAMING_SNAKE` 常量。
- TS/Vue：`camelCase` 变量/函数，`PascalCase` 组件/类型，组件文件名 `PascalCase.vue`。
- IPC 命令名：`snake_case`（如 `create_event`、`get_events_in_range`）。
- 数据库表/列：`snake_case`。

### IPC 命令新增流程（重要）
新增一个后端能力，按顺序做全：
1. `models/` 定义 DTO（`CreateXxxDto`）。
2. `services/` 写业务逻辑。
3. `commands/` 写 `#[tauri::command]`，只做校验 + 调 service。
4. `lib.rs` 的 `invoke_handler` 注册命令。
5. `capabilities/` 声明权限（Tauri 2 权限受此约束）。
6. 前端 `composables/useTauri.ts` 加封装函数。
7. `types/` 加对应 TS 类型。
8. 写测试。

漏掉第 4/5 步 → 前端调用直接报错，这是最常见的坑。

### 错误处理
- 后端统一用 `AppError`（`thiserror`），不 `unwrap()`/`expect()` 在生产路径。
- 前端 `invoke` 调用包 try/catch，错误给用户友好提示（Toast），不吞异常。

---

## 7. 测试要求

核心逻辑**必须**有单元测试，这几块是重灾区，测试覆盖不达标不给合并：

- **RRULE 展开**：各 FREQ + 边界（2月29日、DST、COUNT/UNTIL）。
- **提醒调度**：准时触发、过期补发、snooze 重排队。
- **时区转换**：UTC 存储 → 本地展示 → 跨时区切换。
- **数据完整性**：并发读写、异常断电恢复。
- **`.ics` round-trip**：导出后再导入，结果必须一致。

覆盖率目标：Rust 核心逻辑 > 80%，前端 composable/store > 70%。

---

## 8. 版本边界（别做超前工程）

严格按版本做，不要提前实现后续版本功能污染 MVP：

| 版本 | 范围 |
|------|------|
| **v1.0 MVP** | 日程 CRUD、日/周/月/今日视图、桌面通知提醒、本地 SQLite、主题、托盘 |
| v1.1 | 重复日程、待办、搜索(FTS5)、标签、导入导出、拖拽 |
| v1.2 | 番茄专注、子任务、自然语言输入、免打扰、议程视图 |
| v2.0 | 数据库加密(SQLCipher)、局域网/WebDAV 同步、统计、i18n |

**当前目标是 v1.0。** 除非明确要求，不要动 v1.1+ 的功能。加密、同步这些高成本功能一律押后。

### 已确认的例外（突破红线的可选功能）

| 功能 | 状态 | 说明 |
|------|------|------|
| 天气预报 | 已接入（用户显式确认） | 违反「零外联网络请求」红线。实现为**可选增强**：用户显式配置 API Key 后才启用，断网优雅降级，绝不阻塞核心日程闭环。数据源和风天气 QWeather，HTTP 由后端发起（避开 webview CORS、key 不进前端），key 存环境变量 `RICHENG_WEATHER_API_KEY`（Windows 经 `setx` 持久化），位置/开关存 settings KV 表。UI 在侧栏左下角，监听 `ui.currentDate` 与日历联动。代码：`services/weather_service.rs` + `components/weather/WeatherWidget.vue`。 |

---

## 9. 提交规范

```
feat:     新功能        fix:  修复 bug
refactor: 重构          style: 样式
test:     测试          docs: 文档
chore:    构建/配置
```

- 分支：`main`(稳定) / `dev`(开发) / `feature/*` / `fix/*`。
- commit 信息用中文或英文均可，但格式前缀必须遵循上表。
- 一个 commit 只做一件事，别把重构和功能混在一起。

---

## 10. AI 代理工作准则

1. **先读文档再动手**：不确定需求看 `research.md`，不确定架构看 `TECH_DESIGN.md`。别猜。
2. **没有调查就没有发言权**：改代码前先读相关文件，理解现有实现，别盲目覆盖。
3. **改动最小化**：解决问题用最小改动，不顺手"优化"无关代码。
4. **守住红线**：任何改动都要过"本地优先 / 极简 / 快"三条红线。要加联网功能、要加复杂 UI，先停下来确认。
5. **测试跟上**：写了核心逻辑就写测试，尤其 RRULE、提醒、时区三大坑。
6. **实事求是**：做不到、有风险、有取舍，直说。不确定的地方标注 `TODO` 并说明，不要糊弄过去。
7. **禁止事项**：不改 `research.md`/`TECH_DESIGN.md`（除非明确要求）；不引入大体积依赖破坏"极简/小包体"目标（如 MVP 别硬塞 FullCalendar，日历组件自研）；不加遥测/埋点。

---

*本文件随项目演进更新。发现规范与实际脱节，先提出讨论再改，别默默偏离。*
