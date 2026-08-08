-- v1.1: FTS5 全文搜索 —— 技术设计 9.3
-- 使用 trigram 分词器，支持中文子串搜索（LIKE 查询，索引加速）
-- 对 events 表的 title / description / category 建立全文索引，触发器自动同步
-- 注意：trigram 普通模式不能用 FTS5 的 'delete' 命令语法，必须用标准 DELETE

-- FTS5 虚表（trigram 分词器，普通模式存储数据副本以支持 LIKE）
CREATE VIRTUAL TABLE IF NOT EXISTS events_fts USING fts5(
    title,
    description,
    category,
    tokenize='trigram'
);

-- 回填已有数据（首次创建时）
INSERT INTO events_fts(rowid, title, description, category)
SELECT rowid, title, description, category FROM events WHERE deleted_at IS NULL;

-- 触发器：插入日程时同步 FTS
CREATE TRIGGER IF NOT EXISTS events_fts_ai AFTER INSERT ON events BEGIN
    INSERT INTO events_fts(rowid, title, description, category)
    VALUES (new.rowid, new.title, new.description, new.category);
END;

-- 触发器：删除日程时同步 FTS（标准 DELETE，非 'delete' 命令）
CREATE TRIGGER IF NOT EXISTS events_fts_ad AFTER DELETE ON events BEGIN
    DELETE FROM events_fts WHERE rowid = old.rowid;
END;

-- 触发器：更新日程时同步 FTS
CREATE TRIGGER IF NOT EXISTS events_fts_au AFTER UPDATE ON events BEGIN
    DELETE FROM events_fts WHERE rowid = old.rowid;
    INSERT INTO events_fts(rowid, title, description, category)
    VALUES (new.rowid, new.title, new.description, new.category);
END;
