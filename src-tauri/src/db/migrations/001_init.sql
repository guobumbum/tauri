-- richeng 初始化 Schema —— 技术设计 3.2
-- 时间一律 ISO 8601 UTC 存储；软删除用 deleted_at；ID 用 UUID v4（后端生成）。

-- 迁移版本控制
CREATE TABLE IF NOT EXISTS _migrations (
    version     INTEGER PRIMARY KEY,
    applied_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

-- 日程事件
CREATE TABLE IF NOT EXISTS events (
    id          TEXT PRIMARY KEY,
    title       TEXT NOT NULL,
    description TEXT DEFAULT '',
    location    TEXT DEFAULT '',
    start_time  TEXT NOT NULL,              -- ISO 8601 UTC
    end_time    TEXT,                       -- ISO 8601 UTC, NULL=无结束
    all_day     INTEGER NOT NULL DEFAULT 0, -- 布尔
    color       TEXT DEFAULT '#4F8EF7',
    category    TEXT DEFAULT '',
    rrule       TEXT,                       -- RRULE 字符串 (RFC 5545)
    rrule_until TEXT,                       -- 重复截止 UTC
    exdates     TEXT DEFAULT '[]',          -- 排除日期 JSON 数组（单实例修改时排除母事件该日期）
    parent_id   TEXT,                       -- 重复实例编辑时指向母事件
    created_at  TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at  TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at  TEXT                        -- 软删除
);

CREATE INDEX IF NOT EXISTS idx_events_start ON events(start_time);
CREATE INDEX IF NOT EXISTS idx_events_category ON events(category);
CREATE INDEX IF NOT EXISTS idx_events_deleted ON events(deleted_at);
CREATE INDEX IF NOT EXISTS idx_events_parent ON events(parent_id);

-- 提醒
CREATE TABLE IF NOT EXISTS reminders (
    id          TEXT PRIMARY KEY,
    event_id    TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    trigger_at  TEXT NOT NULL,              -- 实际触发时间 UTC
    offset_min  INTEGER NOT NULL,           -- 提前分钟数（用于重建）
    fired       INTEGER NOT NULL DEFAULT 0, -- 是否已触发
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_reminders_trigger ON reminders(trigger_at, fired);
CREATE INDEX IF NOT EXISTS idx_reminders_event ON reminders(event_id);

-- 子任务 / 清单项（v1.2，预留建表）
CREATE TABLE IF NOT EXISTS checklist_items (
    id          TEXT PRIMARY KEY,
    event_id    TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    content     TEXT NOT NULL,
    completed   INTEGER NOT NULL DEFAULT 0,
    sort_order  INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS idx_checklist_event ON checklist_items(event_id);

-- 待办（v1.1，预留建表）
CREATE TABLE IF NOT EXISTS todos (
    id           TEXT PRIMARY KEY,
    title        TEXT NOT NULL,
    description  TEXT DEFAULT '',
    priority     INTEGER NOT NULL DEFAULT 0, -- 0=无, 1=低, 2=中, 3=高
    completed    INTEGER NOT NULL DEFAULT 0,
    completed_at TEXT,
    due_date     TEXT,
    category     TEXT DEFAULT '',
    sort_order   INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at   TEXT NOT NULL DEFAULT (datetime('now')),
    deleted_at   TEXT
);

CREATE INDEX IF NOT EXISTS idx_todos_priority ON todos(priority, completed);
CREATE INDEX IF NOT EXISTS idx_todos_due ON todos(due_date);

-- 标签（v1.1，预留建表）
CREATE TABLE IF NOT EXISTS tags (
    id    TEXT PRIMARY KEY,
    name  TEXT NOT NULL UNIQUE,
    color TEXT NOT NULL DEFAULT '#888888'
);

-- 日程-标签关联（多对多）
CREATE TABLE IF NOT EXISTS event_tags (
    event_id TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    tag_id   TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    PRIMARY KEY (event_id, tag_id)
);

-- 专注记录（v1.2，预留建表）
CREATE TABLE IF NOT EXISTS focus_sessions (
    id           TEXT PRIMARY KEY,
    event_id     TEXT REFERENCES events(id) ON DELETE SET NULL,
    start_time   TEXT NOT NULL,
    end_time     TEXT,
    duration_min INTEGER,
    completed    INTEGER NOT NULL DEFAULT 0,
    label        TEXT DEFAULT '',
    created_at   TEXT NOT NULL DEFAULT (datetime('now'))
);

-- 应用设置（KV 存储）
CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
