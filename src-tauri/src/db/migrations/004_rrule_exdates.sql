-- v1.1: 重复日程支持 —— exdates 列
-- 001_init.sql 已包含 exdates 列（全新库直接有）。
-- 此迁移仅记录版本号；对缺列的旧库，由 connection.rs 的 Rust 代码动态补列
-- （SQLite 的 ALTER TABLE 不支持 IF NOT EXISTS，无法纯 SQL 条件执行）。
INSERT OR IGNORE INTO _migrations (version) VALUES (4);
