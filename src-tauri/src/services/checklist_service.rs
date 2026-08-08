//! 子任务业务逻辑 —— CRUD + 勾选
use chrono::{DateTime, Utc};
use rusqlite::{params, Row};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::checklist::{ChecklistItem, CreateChecklistDto, UpdateChecklistDto};

fn row_to_item(row: &Row) -> rusqlite::Result<ChecklistItem> {
    let created_s: String = row.get(5)?;
    let created = DateTime::parse_from_rfc3339(&created_s)
        .map_or_else(|_| Utc::now(), |d| d.with_timezone(&Utc));
    Ok(ChecklistItem {
        id: row.get(0)?,
        event_id: row.get(1)?,
        content: row.get(2)?,
        completed: row.get::<_, i64>(3)? != 0,
        sort_order: row.get(4)?,
        created_at: created,
    })
}

/// 列出某日程的全部子任务
pub fn list_for_event(conn: &rusqlite::Connection, event_id: &str) -> AppResult<Vec<ChecklistItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, event_id, content, completed, sort_order, created_at
         FROM checklist_items WHERE event_id = ?1 ORDER BY sort_order, created_at",
    )?;
    let rows = stmt.query_map(params![event_id], row_to_item)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

/// 创建子任务
pub fn create(conn: &rusqlite::Connection, dto: CreateChecklistDto) -> AppResult<ChecklistItem> {
    if dto.content.trim().is_empty() {
        return Err(AppError::Validation("子任务内容不能为空".into()));
    }
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    // sort_order 取当前最大值 + 1
    let max_order: i32 = conn
        .query_row(
            "SELECT COALESCE(MAX(sort_order), 0) FROM checklist_items WHERE event_id = ?1",
            params![dto.event_id],
            |row| row.get(0),
        )
        .unwrap_or(0);
    let item = ChecklistItem {
        id,
        event_id: dto.event_id,
        content: dto.content,
        completed: false,
        sort_order: max_order + 1,
        created_at: now,
    };
    conn.execute(
        "INSERT INTO checklist_items (id, event_id, content, completed, sort_order, created_at)
         VALUES (?1, ?2, ?3, 0, ?4, ?5)",
        params![item.id, item.event_id, item.content, item.sort_order, now.to_rfc3339()],
    )?;
    Ok(item)
}

/// 更新子任务（内容/完成状态/排序）
pub fn update(
    conn: &rusqlite::Connection,
    id: &str,
    dto: UpdateChecklistDto,
) -> AppResult<ChecklistItem> {
    let existing = fetch(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("checklist item {id}")))?;
    let updated = ChecklistItem {
        content: dto.content.unwrap_or(existing.content),
        completed: dto.completed.unwrap_or(existing.completed),
        sort_order: dto.sort_order.unwrap_or(existing.sort_order),
        ..existing
    };
    conn.execute(
        "UPDATE checklist_items SET content=?1, completed=?2, sort_order=?3 WHERE id=?4",
        params![updated.content, i64::from(updated.completed), updated.sort_order, id],
    )?;
    Ok(updated)
}

/// 勾选/取消
pub fn toggle(conn: &rusqlite::Connection, id: &str) -> AppResult<ChecklistItem> {
    let existing = fetch(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("checklist item {id}")))?;
    let updated = ChecklistItem {
        completed: !existing.completed,
        ..existing
    };
    conn.execute(
        "UPDATE checklist_items SET completed=?1 WHERE id=?2",
        params![i64::from(updated.completed), id],
    )?;
    Ok(updated)
}

/// 删除子任务
pub fn delete(conn: &rusqlite::Connection, id: &str) -> AppResult<()> {
    let n = conn.execute("DELETE FROM checklist_items WHERE id=?1", params![id])?;
    if n == 0 {
        return Err(AppError::NotFound(format!("checklist item {id}")));
    }
    Ok(())
}

fn fetch(conn: &rusqlite::Connection, id: &str) -> AppResult<Option<ChecklistItem>> {
    let mut stmt = conn.prepare(
        "SELECT id, event_id, content, completed, sort_order, created_at FROM checklist_items WHERE id=?1",
    )?;
    let mut rows = stmt.query(params![id])?;
    match rows.next()? {
        Some(row) => Ok(Some(row_to_item(row)?)),
        None => Ok(None),
    }
}
