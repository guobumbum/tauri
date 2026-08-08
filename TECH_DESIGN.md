# richeng 技术设计文档

> 版本：v1.0 · 对应 PRD：research.md v1.0
> 技术栈：Tauri 2.x + Vue 3 + TypeScript + SQLite

---

## 1. 系统架构总览

### 1.1 架构风格

采用 **前后端分离的桌面单体架构**：Rust 后端负责数据存储、业务逻辑、系统集成；Vue 3 前端负责 UI 渲染与交互。两者通过 Tauri 的 IPC（invoke/event）通信。

```
┌─────────────────────────────────────────────────────────────┐
│                      richeng 桌面应用                         │
├─────────────────────────────────────────────────────────────┤
│                                                             │
│  ┌─────────────────────────────────────────────────────┐   │
│  │              前端 (WebView / Vue 3)                   │   │
│  │                                                     │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────────────┐  │   │
│  │  │ 日历视图  │  │ 待办视图  │  │  专注模式 (v1.2) │  │   │
│  │  └──────────┘  └──────────┘  └──────────────────┘  │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────────────┐  │   │
│  │  │ 快速新建  │  │ 设置面板  │  │  统计报表 (v2.0) │  │   │
│  │  └──────────┘  └──────────┘  └──────────────────┘  │   │
│  │                                                     │   │
│  │  ┌─────────────────────────────────────────────┐    │   │
│  │  │         状态管理 (Pinia Store)                │    │   │
│  │  │  events · todos · settings · ui · focus      │    │   │
│  │  └─────────────────────────────────────────────┘    │   │
│  └────────────────────────┬────────────────────────────┘   │
│                           │ Tauri IPC (invoke / listen)      │
│  ┌────────────────────────┴────────────────────────────┐   │
│  │              后端 (Rust / Tauri Core)                 │   │
│  │                                                     │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────────────┐  │   │
│  │  │ 日程服务  │  │ 提醒调度  │  │  导入/导出服务    │  │   │
│  │  └──────────┘  └──────────┘  └──────────────────┘  │   │
│  │  ┌──────────┐  ┌──────────┐  ┌──────────────────┐  │   │
│  │  │ 数据仓库  │  │ 系统集成  │  │  备份服务         │  │   │
│  │  │ (SQLite)  │  │ (托盘/通知)│  │                  │  │   │
│  │  └──────────┘  └──────────┘  └──────────────────┘  │   │
│  └─────────────────────────────────────────────────────┘   │
│                                                             │
└─────────────────────────────────────────────────────────────┘
```

### 1.2 核心设计决策

| 决策 | 选择 | 理由 |
|------|------|------|
| 桌面框架 | Tauri 2.x | 包体积小、启动快、内存低、原生系统集成 |
| 前端框架 | Vue 3 + Composition API | 轻量、上手快、与 Tauri 生态兼容好 |
| 样式方案 | Tailwind CSS 4 | 原子化 CSS、极简风格适配、树摇干净 |
| 数据库 | SQLite (WAL) | 单文件、零配置、事务安全、成熟 |
| 时间处理 | chrono (Rust) + dayjs (前端) | 时区安全、体积小 |
| 重复规则 | RRULE (RFC 5545) | 标准兼容，导出 .ics 无缝对接 |

---

## 2. 项目目录结构

```
richeng/
├── src-tauri/                    # Rust 后端
│   ├── Cargo.toml
│   ├── tauri.conf.json           # Tauri 配置（窗口、权限、打包）
│   ├── capabilities/             # Tauri 2 权限声明
│   ├── icons/                    # 应用图标
│   └── src/
│       ├── main.rs               # 入口
│       ├── lib.rs                # Tauri setup
│       ├── commands/             # IPC 命令（前端可调用）
│       │   ├── mod.rs
│       │   ├── event_cmd.rs      # 日程 CRUD
│       │   ├── reminder_cmd.rs   # 提醒管理
│       │   ├── todo_cmd.rs       # 待办管理
│       │   ├── settings_cmd.rs   # 设置读写
│       │   ├── import_export.rs  # 导入导出
│       │   └── backup_cmd.rs     # 备份恢复
│       ├── services/             # 业务逻辑
│       │   ├── mod.rs
│       │   ├── event_service.rs  # 日程业务（含 RRULE 展开）
│       │   ├── reminder_scheduler.rs  # 提醒调度器
│       │   ├── ics_parser.rs     # .ics 解析/生成
│       │   └── backup_service.rs
│       ├── models/               # 数据模型
│       │   ├── mod.rs
│       │   ├── event.rs
│       │   ├── reminder.rs
│       │   ├── todo.rs
│       │   └── settings.rs
│       ├── db/                   # 数据库层
│       │   ├── mod.rs
│       │   ├── connection.rs     # 连接池管理
│       │   ├── migrations/       # Schema 迁移脚本
│       │   │   ├── 001_init.sql
│       │   │   └── ...
│       │   └── repository.rs     # 通用 DAO 接口
│       ├── tray.rs               # 系统托盘
│       └── errors.rs             # 统一错误类型
│
├── src/                          # Vue 3 前端
│   ├── main.ts                   # 入口
│   ├── App.vue
│   ├── router/
│   │   └── index.ts              # 路由（各视图页面）
│   ├── stores/                   # Pinia 状态管理
│   │   ├── events.ts             # 日程 store
│   │   ├── todos.ts              # 待办 store
│   │   ├── settings.ts           # 设置 store
│   │   ├── ui.ts                 # UI 状态（当前视图、侧栏等）
│   │   └── focus.ts              # 专注模式 store (v1.2)
│   ├── views/                    # 页面组件
│   │   ├── TodayView.vue         # 今日视图
│   │   ├── DayView.vue           # 日视图
│   │   ├── WeekView.vue          # 周视图
│   │   ├── MonthView.vue         # 月视图
│   │   ├── AgendaView.vue        # 议程列表 (v1.2)
│   │   └── SettingsView.vue      # 设置
│   ├── components/               # 通用组件
│   │   ├── calendar/
│   │   │   ├── MiniCalendar.vue  # 侧边迷你月历
│   │   │   ├── TimeGrid.vue      # 时间网格
│   │   │   ├── EventBlock.vue    # 日程块
│   │   │   └── CurrentTimeLine.vue # 当前时间线
│   │   ├── event/
│   │   │   ├── QuickCreate.vue   # 快速新建弹窗
│   │   │   ├── EventForm.vue     # 日程编辑表单
│   │   │   └── EventDetail.vue   # 日程详情
│   │   ├── todo/
│   │   │   ├── TodoList.vue
│   │   │   └── TodoItem.vue
│   │   ├── common/
│   │   │   ├── AppHeader.vue     # 顶部操作栏
│   │   │   ├── Sidebar.vue       # 侧边栏
│   │   │   ├── StatusBar.vue     # 底部状态栏
│   │   │   ├── ThemeToggle.vue
│   │   │   └── Toast.vue         # 轻提示
│   │   └── focus/                # (v1.2)
│   │       └── PomodoroTimer.vue
│   ├── composables/              # 组合式函数
│   │   ├── useEvents.ts          # 日程数据操作
│   │   ├── useTauri.ts           # IPC 封装
│   │   ├── useShortcuts.ts       # 快捷键
│   │   └── useTheme.ts           # 主题切换
│   ├── utils/
│   │   ├── date.ts               # 日期工具函数
│   │   ├── rrule.ts              # RRULE 前端展开（用于 UI 渲染）
│   │   └── constants.ts
│   ├── styles/
│   │   ├── main.css              # Tailwind 入口
│   │   └── themes/
│   │       ├── light.css
│   │       └── dark.css
│   ├── locales/                  # i18n (预留)
│   │   ├── zh-CN.json
│   │   └── en-US.json
│   └── types/                    # TypeScript 类型定义
│       ├── event.ts
│       ├── todo.ts
│       └── settings.ts
│
├── public/                       # 静态资源
├── index.html
├── package.json
├── tsconfig.json
├── tailwind.config.ts
├── vite.config.ts
├── research.md                   # PRD
├── TECH_DESIGN.md                # 本文档
└── README.md
```

---

## 3. 数据库设计

### 3.1 总体策略

- 使用 SQLite WAL 模式，兼顾写入性能与并发读取安全。
- 数据库文件位置：`{用户数据目录}/richeng/data.db`（Windows: `%APPDATA%/richeng/`，macOS: `~/Library/Application Support/richeng/`，Linux: `~/.local/share/richeng/`）。
- Schema 迁移通过内嵌 SQL 文件顺序执行，版本号记录在 `_migrations` 表。

### 3.2 核心表结构

```sql
-- 迁移版本控制
CREATE TABLE _migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

-- 日程事件
CREATE TABLE events (
    id          TEXT PRIMARY KEY,          -- UUID v4
    title       TEXT NOT NULL,
    description TEXT DEFAULT '',
    location    TEXT DEFAULT '',
    start_time  TEXT NOT NULL,             -- ISO 8601 UTC
    end_time    TEXT,                      -- ISO 8601 UTC, NULL=无结束
    all_day     INTEGER NOT NULL DEFAULT 0,-- 布尔
    color       TEXT DEFAULT '#4F8EF7',    -- 十六进制颜色
    category    TEXT DEFAULT '',           -- 分类名
    rrule       TEXT,                      -- RRULE 字符串 (RFC 5545)
    rrule_until TEXT,                      -- 重复截止 UTC
    parent_id   TEXT,                      -- 重复实例编辑时指向母事件
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at  TEXT                       -- 软删除
);

CREATE INDEX idx_events_start ON events(start_time);
CREATE INDEX idx_events_category ON events(category);
CREATE INDEX idx_events_deleted ON events(deleted_at);

-- 提醒
CREATE TABLE reminders (
    id          TEXT PRIMARY KEY,
    event_id    TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    trigger_at  TEXT NOT NULL,             -- 实际触发时间 UTC
    offset_min  INTEGER NOT NULL,          -- 提前分钟数（用于重建）
    fired       INTEGER NOT NULL DEFAULT 0,-- 是否已触发
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX idx_reminders_trigger ON reminders(trigger_at, fired);
CREATE INDEX idx_reminders_event ON reminders(event_id);

-- 子任务 / 清单项
CREATE TABLE checklist_items (
    id          TEXT PRIMARY KEY,
    event_id    TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    content     TEXT NOT NULL,
    completed   INTEGER NOT NULL DEFAULT 0,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX idx_checklist_event ON checklist_items(event_id);

-- 待办（独立于日程的任务）
CREATE TABLE todos (
    id          TEXT PRIMARY KEY,
    title       TEXT NOT NULL,
    description TEXT DEFAULT '',
    priority    INTEGER NOT NULL DEFAULT 0,-- 0=无, 1=低, 2=中, 3=高
    completed   INTEGER NOT NULL DEFAULT 0,
    completed_at TEXT,
    due_date    TEXT,                      -- 可选截止日期
    category    TEXT DEFAULT '',
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at  TEXT
);

CREATE INDEX idx_todos_priority ON todos(priority, completed);
CREATE INDEX idx_todos_due ON todos(due_date);

-- 标签
CREATE TABLE tags (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL UNIQUE,
    color       TEXT NOT NULL DEFAULT '#888888'
);

-- 日程-标签关联（多对多）
CREATE TABLE event_tags (
    event_id    TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    tag_id      TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (event_id, tag_id)
);

-- 专注记录 (v1.2)
CREATE TABLE focus_sessions (
    id          TEXT PRIMARY KEY,
    event_id    TEXT REFERENCES events(id) ON DELETE SET NULL,
    start_time  TEXT NOT NULL,
    end_time    TEXT,
    duration_min INTEGER,                 -- 实际专注分钟
    completed   INTEGER NOT NULL DEFAULT 0,-- 是否完成整个番茄
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

-- 应用设置（KV 存储）
CREATE TABLE settings (
    key         TEXT PRIMARY KEY,
    value       TEXT NOT NULL
);
```

### 3.3 ID 策略

使用 UUID v4（Rust `uuid` crate 生成），避免多设备同步时 ID 冲突。前端 TypeScript 也用 UUID（`crypto.randomUUID()`），但权威生成统一在后端。

### 3.4 软删除

`events` 和 `todos` 表使用 `deleted_at` 列软删除，支持撤销操作和回收站。定期清理策略：超过 30 天的软删除记录在备份时物理清除。

---

## 4. 核心模块设计

### 4.1 提醒调度器（Reminder Scheduler）

这是系统最关键的后台模块——用户关闭窗口后仍需准时触发通知。

**设计方案：**

```
┌──────────────────────────────────────────────┐
│           Reminder Scheduler (Rust)           │
│                                              │
│  ┌──────────────┐    ┌────────────────────┐  │
│  │  定时轮询线程  │───>│  通知触发器         │  │
│  │  (每30秒)     │    │  (系统原生通知)     │  │
│  └──────────────┘    └────────────────────┘  │
│         │                                    │
│         │ 查询未来 5 分钟内待触发              │
│         ▼                                    │
│  ┌──────────────┐                            │
│  │   SQLite     │                            │
│  │  reminders   │                            │
│  └──────────────┘                            │
└──────────────────────────────────────────────┘
```

**工作流程：**

1. 应用启动时，后台 spawn 一个调度线程。
2. 每 30 秒轮询 `reminders` 表：`SELECT * FROM reminders WHERE fired = 0 AND trigger_at <= datetime('now', '+5 minutes')`。
3. 将匹配结果加入内存优先队列（按 `trigger_at` 排序）。
4. 精确到秒的定时器到点触发系统通知（`tauri-plugin-notification`）。
5. 触发后标记 `fired = 1`。
6. 重复日程：在母事件下一次实例生成时，同步创建对应的 reminder 记录。

**可靠性保证：**
- 窗口关闭后，Tauri 进程仍在托盘运行，调度线程不中断。
- 异常恢复：启动时检查过期未触发的提醒，补发"已过期"通知。
- WAL 模式确保调度线程与主线程读写不冲突。

### 4.2 重复日程引擎（RRULE）

**存储方式：** 只存母事件 + RRULE 字符串，不预生成实例。

**查询展开：**

```rust
/// 给定时间窗口，展开重复日程为具体实例
fn expand_recurring(event: &Event, window_start: DateTime<Utc>, window_end: DateTime<Utc>) -> Vec<EventInstance> {
    // 1. 解析 RRULE 字符串
    // 2. 在 [window_start, window_end] 范围内生成实例
    // 3. 剔除 EXDATE（排除日期）
    // 4. 应用单实例修改（parent_id 关联）
    // 5. 返回实例列表
}
```

**Rust 库选择：** 使用 `rrule` crate 或自研轻量解析器（RFC 5545 子集：FREQ, INTERVAL, BYDAY, BYMONTHDAY, COUNT, UNTIL）。

**单实例修改：** 用户修改重复日程的某一次实例时：
1. 创建新 event 记录，`parent_id` 指向母事件。
2. 母事件添加 EXDATE 排除该日期。
3. 查询时合并母事件实例 + 独立修改实例。

### 4.3 IPC 接口设计

Tauri 2.x 使用 `#[tauri::command]` 宏定义 IPC 接口，前端通过 `invoke()` 调用。

**日程模块接口：**

```rust
// 创建日程
#[tauri::command]
async fn create_event(payload: CreateEventDto) -> Result<Event, AppError>;

// 更新日程
#[tauri::command]
async fn update_event(id: String, payload: UpdateEventDto) -> Result<Event, AppError>;

// 删除日程（软删除）
#[tauri::command]
async fn delete_event(id: String) -> Result<(), AppError>;

// 查询时间范围内的日程（含重复展开）
#[tauri::command]
async fn get_events_in_range(start: String, end: String) -> Result<Vec<EventInstance>, AppError>;

// 搜索日程
#[tauri::command]
async fn search_events(query: String, limit: u32) -> Result<Vec<Event>, AppError>;

// 导入 .ics
#[tauri::command]
async fn import_ics(file_path: String) -> Result<ImportResult, AppError>;

// 导出 .ics
#[tauri::command]
async fn export_ics(start: Option<String>, end: Option<String>) -> Result<String, AppError>;
```

**前端调用示例：**

```typescript
import { invoke } from '@tauri-apps/api/core'

// 查询本周日程
const events = await invoke<EventInstance[]>('get_events_in_range', {
  start: weekStart.toISOString(),
  end: weekEnd.toISOString()
})
```

**后端事件推送（Rust → 前端）：**

```rust
// 提醒触发时，后端推送事件到前端
app_handle.emit("reminder-fired", ReminderPayload { event_id, title, trigger_at })?;
```

```typescript
// 前端监听
import { listen } from '@tauri-apps/api/event'

listen<ReminderPayload>('reminder-fired', (event) => {
  showInAppReminder(event.payload)
})
```

### 4.4 全部 IPC 命令清单

| 模块 | 命令 | 说明 | 版本 |
|------|------|------|------|
| event | `create_event` | 新建日程 | v1.0 |
| event | `update_event` | 编辑日程 | v1.0 |
| event | `delete_event` | 删除日程 | v1.0 |
| event | `get_events_in_range` | 按时间范围查询 | v1.0 |
| event | `search_events` | 全文搜索 | v1.1 |
| reminder | `get_pending_reminders` | 查询待触发提醒 | v1.0 |
| reminder | `dismiss_reminder` | 标记已处理 | v1.0 |
| reminder | `snooze_reminder` | 稍后再提醒 | v1.0 |
| todo | `create_todo` | 新建待办 | v1.1 |
| todo | `update_todo` | 编辑待办 | v1.1 |
| todo | `delete_todo` | 删除待办 | v1.1 |
| todo | `list_todos` | 待办列表 | v1.1 |
| todo | `toggle_todo` | 勾选完成 | v1.1 |
| settings | `get_settings` | 读取全部设置 | v1.0 |
| settings | `update_setting` | 更新单项设置 | v1.0 |
| io | `import_ics` | 导入 .ics | v1.1 |
| io | `export_ics` | 导出 .ics | v1.1 |
| io | `export_json` | 导出 JSON | v1.1 |
| backup | `create_backup` | 手动备份 | v1.1 |
| backup | `restore_backup` | 恢复备份 | v1.1 |
| backup | `list_backups` | 查看备份列表 | v1.1 |
| focus | `start_focus` | 开始专注 | v1.2 |
| focus | `end_focus` | 结束专注 | v1.2 |
| focus | `get_focus_stats` | 专注统计 | v1.2 |

---

## 5. 前端架构

### 5.1 路由设计

```typescript
const routes = [
  { path: '/', redirect: '/today' },
  { path: '/today', component: TodayView },
  { path: '/day/:date?', component: DayView },
  { path: '/week/:date?', component: WeekView },
  { path: '/month/:date?', component: MonthView },
  { path: '/agenda', component: AgendaView },        // v1.2
  { path: '/settings', component: SettingsView },
]
```

### 5.2 状态管理（Pinia）

```typescript
// stores/events.ts
export const useEventsStore = defineStore('events', () => {
  const events = ref<EventInstance[]>([])
  const currentRange = ref<{ start: string; end: string }>()
  const loading = ref(false)

  // 从后端加载指定范围日程
  async function fetchEvents(start: string, end: string) { ... }
  // 创建日程（调用后端 + 更新本地）
  async function createEvent(dto: CreateEventDto) { ... }
  // 乐观更新：先改本地状态，再同步后端
  async function updateEvent(id: string, dto: UpdateEventDto) { ... }

  return { events, loading, fetchEvents, createEvent, updateEvent }
})
```

### 5.3 日历组件架构

自研轻量日历组件（不引入 FullCalendar，避免依赖体积过大）：

```
components/calendar/
├── TimeGrid.vue           # 时间轴网格（日/周视图共用）
│   ├── props: date, events, hourHeight
│   ├── slot: 每个时间格的自定义内容
│   └── emit: slot-click, event-drag
├── MonthGrid.vue          # 月视图网格
│   ├── props: month, events
│   └── emit: day-click, event-click
├── EventBlock.vue         # 单条日程渲染块
│   ├── props: event, view-type
│   ├── 计算定位（top, height）
│   └── emit: click, drag-start
├── CurrentTimeLine.vue    # 红色当前时间线
│   └── 每分钟更新位置
└── MiniCalendar.vue       # 侧边迷你月历
    ├── props: selected-date
    └── emit: date-select
```

### 5.4 快捷键系统

```typescript
// composables/useShortcuts.ts
const shortcuts: Shortcut[] = [
  { key: 'ctrl+n', action: 'quick-create', global: true },  // 全局快速新建
  { key: 'ctrl+f', action: 'search', global: false },       // 搜索
  { key: 't', action: 'go-today', global: false },          // 跳转今天
  { key: '1', action: 'view-day', global: false },          // 切日视图
  { key: '2', action: 'view-week', global: false },         // 切周视图
  { key: '3', action: 'view-month', global: false },        // 切月视图
  { key: 'Escape', action: 'close-modal', global: false },
]
```

全局快捷键通过 Tauri `globalShortcut` 插件注册，应用内快捷键通过前端 `useShortcuts` 组合式函数处理。

### 5.5 主题系统

```css
/* Tailwind + CSS 变量方案 */
:root {
  --color-bg-primary: #ffffff;
  --color-bg-secondary: #f8f9fa;
  --color-text-primary: #1a1a2e;
  --color-text-secondary: #6b7280;
  --color-accent: #4F8EF7;
  --color-border: #e5e7eb;
  --color-today-highlight: #EEF4FF;
  --color-time-indicator: #EF4444;
}

[data-theme='dark'] {
  --color-bg-primary: #1a1a2e;
  --color-bg-secondary: #16213e;
  --color-text-primary: #e0e0e0;
  --color-text-secondary: #9ca3af;
  --color-accent: #6BA3FF;
  --color-border: #2d3748;
  --color-today-highlight: #1e293b;
  --color-time-indicator: #F87171;
}
```

---

## 6. 后端核心实现

### 6.1 数据库连接管理

```rust
use rusqlite::Connection;
use std::sync::Mutex;
use tauri::State;

pub struct DbState(pub Mutex<Connection>);

// 初始化
pub fn init_db(app_data_dir: &Path) -> Result<Connection, AppError> {
    let db_path = app_data_dir.join("data.db");
    let conn = Connection::open(&db_path)?;
    
    // 开启 WAL 模式
    conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")?;
    
    // 执行迁移
    run_migrations(&conn)?;
    
    Ok(conn)
}
```

### 6.2 统一错误处理

```rust
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error, Serialize)]
pub enum AppError {
    #[error("数据库错误: {0}")]
    Database(String),
    #[error("参数无效: {0}")]
    Validation(String),
    #[error("未找到: {0}")]
    NotFound(String),
    #[error("IO 错误: {0}")]
    Io(String),
    #[error("解析错误: {0}")]
    Parse(String),
}

// 让 Tauri 序列化错误到前端
impl From<AppError> for tauri::ipc::InvokeError {
    fn from(e: AppError) -> Self {
        tauri::ipc::InvokeError::from(e.to_string())
    }
}
```

### 6.3 数据模型

```rust
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub title: String,
    pub description: String,
    pub location: String,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub all_day: bool,
    pub color: String,
    pub category: String,
    pub rrule: Option<String>,
    pub parent_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventInstance {
    #[serde(flatten)]
    pub event: Event,
    pub instance_start: DateTime<Utc>,  // 该实例的实际开始时间
    pub instance_end: Option<DateTime<Utc>>,
    pub is_recurring_instance: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreateEventDto {
    pub title: String,
    pub description: Option<String>,
    pub location: Option<String>,
    pub start_time: String,  // ISO 8601
    pub end_time: Option<String>,
    pub all_day: Option<bool>,
    pub color: Option<String>,
    pub category: Option<String>,
    pub rrule: Option<String>,
    pub reminders: Option<Vec<i32>>,  // 提前分钟数列表
}
```

### 6.4 系统托盘

```rust
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager,
};

pub fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "show", "打开主窗口", true, None::<&str>)?;
    let next = MenuItem::with_id(app, "next", "下一个提醒：无", false, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    
    let menu = Menu::with_items(app, &[&show, &next, &quit])?;
    
    TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .on_menu_event(|app, event| {
            match event.id.as_ref() {
                "show" => { /* 显示主窗口 */ }
                "quit" => { app.exit(0); }
                _ => {}
            }
        })
        .build(app)?;
    
    Ok(())
}
```

---

## 7. 开发规范与工具链

### 7.1 前端

| 工具 | 用途 |
|------|------|
| Vite 6 | 构建工具 |
| TypeScript 5.x (strict) | 类型安全 |
| ESLint + @antfu/eslint-config | 代码规范 |
| Prettier | 格式化 |
| Vitest | 单元测试 |
| Playwright | E2E 测试 |

### 7.2 后端

| 工具 | 用途 |
|------|------|
| Rust 2024 edition | 语言版本 |
| clippy (pedantic) | Lint |
| rustfmt | 格式化 |
| cargo test | 单元测试 |
| cargo audit | 依赖安全审计 |

### 7.3 Git 规范

```
feat:     新功能
fix:      修复 bug
refactor: 重构（不改行为）
style:    样式调整
test:     测试
docs:     文档
chore:    构建/工具/配置
```

分支策略：
- `main` — 稳定发布分支
- `dev` — 日常开发
- `feature/*` — 功能分支
- `fix/*` — 修复分支

### 7.4 包依赖（关键）

**前端 package.json 核心依赖：**

```json
{
  "dependencies": {
    "vue": "^3.5",
    "@tauri-apps/api": "^2.0",
    "@tauri-apps/plugin-notification": "^2.0",
    "@tauri-apps/plugin-global-shortcut": "^2.0",
    "pinia": "^2.2",
    "vue-router": "^4.4",
    "dayjs": "^1.11"
  },
  "devDependencies": {
    "@tauri-apps/cli": "^2.0",
    "vite": "^6.0",
    "typescript": "^5.6",
    "@vitejs/plugin-vue": "^5.0",
    "tailwindcss": "^4.0",
    "vitest": "^2.0"
  }
}
```

**后端 Cargo.toml 核心依赖：**

```toml
[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
tauri-plugin-notification = "2"
tauri-plugin-global-shortcut = "2"
tauri-plugin-sql = { version = "2", features = ["sqlite"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
chrono = { version = "0.4", features = ["serde"] }
uuid = { version = "1", features = ["v4"] }
rusqlite = { version = "0.32", features = ["bundled"] }
thiserror = "2"
tokio = { version = "1", features = ["time", "sync"] }
```

---

## 8. 构建与发布

### 8.1 开发环境搭建

```bash
# 前置要求
# - Node.js >= 20
# - Rust >= 1.80
# - 系统依赖：参考 Tauri 2 官方文档

# 克隆项目
git clone <repo> richeng && cd richeng

# 安装前端依赖
npm install

# 开发模式（热重载）
npm run tauri dev
```

### 8.2 打包发布

```bash
# 生产构建
npm run tauri build

# 产物位置
# Windows: src-tauri/target/release/bundle/msi/richeng_x.x.x_x64.msi
# macOS:   src-tauri/target/release/bundle/dmg/richeng_x.x.x_aarch64.dmg
# Linux:   src-tauri/target/release/bundle/deb/richeng_x.x.x_amd64.deb
```

### 8.3 CI/CD（GitHub Actions 示例）

```yaml
name: Build & Release
on:
  push:
    tags: ['v*']

jobs:
  build:
    strategy:
      matrix:
        os: [windows-latest, macos-latest, ubuntu-22.04]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: actions/setup-node@v4
        with: { node-version: '20' }
      - uses: dtolnay/rust-toolchain@stable
      - run: npm install
      - uses: tauri-apps/tauri-action@v0
        with:
          tagName: ${{ github.ref_name }}
          releaseName: 'richeng ${{ github.ref_name }}'
```

---

## 9. 性能优化策略

### 9.1 启动优化

- Tauri 使用系统 WebView（不打包 Chromium），冷启动固有优势。
- 数据库连接池在后台线程预热，不阻塞 UI 渲染。
- 前端首屏只加载"今日视图"所需代码（路由懒加载）。
- 资源内联 + gzip 压缩，前端资产控制在 < 500KB。

### 9.2 渲染优化

- 月视图：虚拟化超出可视区域的日程块。
- 周视图：只渲染当前时间 ±6 小时的事件，滚动时按需加载。
- 列表视图：大数据量时虚拟滚动（`vue-virtual-scroller`）。
- 日程块定位用 CSS transform（GPU 加速），避免触发重排。

### 9.3 数据查询优化

- 时间范围查询走 `idx_events_start` 索引。
- 重复日程展开按视图窗口按需计算（周视图只展开一周）。
- 搜索走 SQLite FTS5 全文索引（v1.1 添加）。
- 大批量读取使用只读连接，不竞争写锁。

---

## 10. 测试策略

### 10.1 测试分层

| 层次 | 范围 | 工具 | 覆盖目标 |
|------|------|------|---------|
| 单元测试 (Rust) | 业务逻辑、RRULE 展开、时区转换 | `cargo test` | > 80% 核心逻辑 |
| 单元测试 (前端) | 组合式函数、日期工具、Store | Vitest | > 70% |
| 组件测试 | Vue 组件渲染与交互 | Vitest + @vue/test-utils | 关键组件 |
| E2E 测试 | 完整用户流程 | Playwright / WebDriver | 冒烟用例 |

### 10.2 关键测试场景

**必须覆盖：**
- RRULE 展开：各种 FREQ + 边界（2月29日、DST 切换、COUNT/UNTIL）
- 提醒调度：准时触发、过期补发、snooze 重新排队
- 数据完整性：并发读写、异常断电恢复
- 时区：UTC 存储 → 本地展示 → 跨时区切换
- 导入导出：`.ics` round-trip（导出后再导入结果一致）

---

## 11. 安全设计

### 11.1 数据安全

- SQLite WAL + 每次写操作事务包裹，确保原子性。
- v2.0 加密方案：SQLCipher 替换标准 SQLite，密钥用 Argon2id 从主密码派生。
- 备份文件与主库格式一致（可选加密），存放用户指定目录。

### 11.2 应用安全

- Tauri 2 CSP 白名单：仅允许加载本地资源，禁止外部脚本。
- IPC 命令权限受 `capabilities/` 配置约束，不暴露超必要 API。
- 无外联网络请求（MVP 阶段），用户可验证：断网仍可正常使用。
- 前端输入校验 + 后端参数校验双重保险，防 SQL 注入（rusqlite 参数化查询）。

### 11.3 更新安全

- 使用 Tauri updater 插件签名验证（v2.0 阶段）。
- 更新包 RSA/Ed25519 签名，验证通过才安装。

---

## 12. 版本迭代开发计划

### 12.1 MVP (v1.0) 开发里程碑

| 阶段 | 周期 | 内容 |
|------|------|------|
| M1: 骨架搭建 | 1 周 | Tauri 项目初始化、DB schema、前端脚手架、路由 |
| M2: 日程 CRUD | 1.5 周 | 后端日程服务 + 前端新建/编辑/删除 |
| M3: 日历视图 | 2 周 | 日/周/月视图组件、今日视图 |
| M4: 提醒系统 | 1 周 | 调度器、系统通知、提前提醒 |
| M5: 系统集成 | 0.5 周 | 托盘常驻、主题切换、全局快捷键 |
| M6: 测试打磨 | 1 周 | 核心测试、Bug 修复、性能优化 |

**MVP 总工期预估：约 7 周（单人全职） / 4 周（双人）**

### 12.2 后续版本节奏

- v1.1（MVP 后 4 周）：重复日程、待办、搜索、标签、导入导出
- v1.2（v1.1 后 4 周）：番茄专注、子任务、自然语言、免打扰
- v2.0（v1.2 后 6-8 周）：加密、同步、统计、多语言

---

## 附录：技术风险与对策

| 风险 | 概率 | 影响 | 对策 |
|------|------|------|------|
| RRULE 解析边界复杂 | 高 | 中 | MVP 只支持简单规则子集；用标准 crate，配合大量测试用例 |
| Tauri 2 生态插件不成熟 | 中 | 中 | 关键功能自研 Rust 实现，减少对第三方插件依赖 |
| 跨平台 UI 一致性 | 中 | 低 | Web 渲染天然跨平台；系统通知 API 按平台适配 |
| 大量日程性能退化 | 低 | 中 | 虚拟滚动 + 索引 + 分页查询；万级数据压测 |
| SQLite 并发写冲突 | 低 | 高 | WAL 模式 + 单写入连接互斥锁；读写分离 |

---

*文档结束 · 技术方案变更请同步更新本文档版本号。*
