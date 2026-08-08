//! 标签业务逻辑 —— CRUD + 日程关联/解除 + 查询
use rusqlite::{params, Row};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::tag::{CreateTagDto, Tag, UpdateTagDto};

const DEFAULT_COLOR: &str = "#888888";

fn row_to_tag(row: &Row) -> rusqlite::Result<Tag> {
    Ok(Tag {
        id: row.get(0)?,
        name: row.get(1)?,
        color: row.get(2)?,
    })
}

/// 列出全部标签（按名称排序）
pub fn list_tags(conn: &rusqlite::Connection) -> AppResult<Vec<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, color FROM tags ORDER BY name")?;
    let rows = stmt.query_map([], row_to_tag)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

/// 创建标签（名称唯一约束）
pub fn create_tag(conn: &rusqlite::Connection, dto: CreateTagDto) -> AppResult<Tag> {
    let name = dto.name.trim();
    if name.is_empty() {
        return Err(AppError::Validation("标签名不能为空".into()));
    }
    let id = Uuid::new_v4().to_string();
    let color = dto.color.unwrap_or_else(|| DEFAULT_COLOR.into());
    conn.execute(
        "INSERT INTO tags (id, name, color) VALUES (?1, ?2, ?3)",
        params![id, name, color],
    )?;
    Ok(Tag { id, name: name.into(), color })
}

/// 更新标签
pub fn update_tag(
    conn: &rusqlite::Connection,
    id: &str,
    dto: UpdateTagDto,
) -> AppResult<Tag> {
    let existing = fetch_tag(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("tag {id}")))?;
    let updated = Tag {
        name: dto.name.unwrap_or(existing.name),
        color: dto.color.unwrap_or(existing.color),
        id: existing.id,
    };
    conn.execute(
        "UPDATE tags SET name=?1, color=?2 WHERE id=?3",
        params![updated.name, updated.color, id],
    )?;
    Ok(updated)
}

/// 删除标签（event_tags 因 ON DELETE CASCADE 自动清理）
pub fn delete_tag(conn: &rusqlite::Connection, id: &str) -> AppResult<()> {
    let n = conn.execute("DELETE FROM tags WHERE id=?1", params![id])?;
    if n == 0 {
        return Err(AppError::NotFound(format!("tag {id}")));
    }
    Ok(())
}

fn fetch_tag(conn: &rusqlite::Connection, id: &str) -> AppResult<Option<Tag>> {
    let mut stmt = conn.prepare("SELECT id, name, color FROM tags WHERE id=?1")?;
    let mut rows = stmt.query(params![id])?;
    match rows.next()? {
        Some(row) => Ok(Some(row_to_tag(row)?)),
        None => Ok(None),
    }
}

/// 为日程关联标签（批量）
pub fn set_event_tags(
    conn: &rusqlite::Connection,
    event_id: &str,
    tag_ids: &[String],
) -> AppResult<()> {
    // 先清空旧关联，再批量插入
    conn.execute(
        "DELETE FROM event_tags WHERE event_id=?1",
        params![event_id],
    )?;
    for tid in tag_ids {
        conn.execute(
            "INSERT OR IGNORE INTO event_tags (event_id, tag_id) VALUES (?1, ?2)",
            params![event_id, tid],
        )?;
    }
    Ok(())
}

/// 查询日程关联的标签 id 列表
pub fn list_tags_for_event(
    conn: &rusqlite::Connection,
    event_id: &str,
) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare("SELECT tag_id FROM event_tags WHERE event_id=?1")?;
    let rows = stmt.query_map(params![event_id], |row| row.get::<_, String>(0))?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}
