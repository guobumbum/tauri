-- v1.1 修复: FTS5 触发器改用标准 DELETE（trigram 普通模式不支持 'delete' 命令语法）
-- 问题：002 迁移用 FTS5 'delete' 命令，trigram 普通模式下报 "SQL logic error"
-- 修复：删除/更新触发器改用标准 DELETE FROM events_fts WHERE rowid=

DROP TRIGGER IF EXISTS events_fts_ai;
DROP TRIGGER IF EXISTS events_fts_ad;
DROP TRIGGER IF EXISTS events_fts_au;

-- 重建为标准 DELETE 语法
CREATE TRIGGER IF NOT EXISTS events_fts_ai AFTER INSERT ON events BEGIN
    INSERT INTO events_fts(rowid, title, description, category)
    VALUES (new.rowid, new.title, new.description, new.category);
END;

CREATE TRIGGER IF NOT EXISTS events_fts_ad AFTER DELETE ON events BEGIN
    DELETE FROM events_fts WHERE rowid = old.rowid;
END;

CREATE TRIGGER IF NOT EXISTS events_fts_au AFTER UPDATE ON events BEGIN
    DELETE FROM events_fts WHERE rowid = old.rowid;
    INSERT INTO events_fts(rowid, title, description, category)
    VALUES (new.rowid, new.title, new.description, new.category);
END;
