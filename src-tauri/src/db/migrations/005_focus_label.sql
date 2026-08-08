-- v1.2 扩展: focus_sessions 加专注事项名称与标签
ALTER TABLE focus_sessions ADD COLUMN label TEXT DEFAULT '';
