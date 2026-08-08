//! 待办业务逻辑 —— CRUD + 勾选 + 列表查询
use chrono::{DateTime, Utc};
use rusqlite::{params, Row};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::todo::{CreateTodoDto, Todo, TodoFilter, UpdateTodoDto};

fn parse_dt(s: &str) -> AppResult<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| AppError::Parse(format!("时间解析失败: {e}")))
}

fn row_to_todo(row: &Row) -> rusqlite::Result<Todo> {
    let completed_at_s: Option<String> = row.get(5)?;
    let due_date_s: Option<String> = row.get(6)?;
    let created_s: String = row.get(9)?;
    let updated_s: String = row.get(10)?;
    let parse = |s: &str| -> Option<DateTime<Utc>> {
        DateTime::parse_from_rfc3339(s)
            .ok()
            .map(|d| d.with_timezone(&Utc))
    };
    Ok(Todo {
        id: row.get(0)?,
        title: row.get(1)?,
        description: row.get(2)?,
        priority: row.get(3)?,
        completed: row.get::<_, i64>(4)? != 0,
        completed_at: completed_at_s.as_deref().and_then(parse),
        due_date: due_date_s.as_deref().and_then(parse),
        category: row.get(7)?,
        sort_order: row.get(8)?,
        created_at: parse(&created_s).unwrap_or_else(Utc::now),
        updated_at: parse(&updated_s).unwrap_or_else(Utc::now),
    })
}

const TODO_COLUMNS: &str = "id, title, description, priority, completed, completed_at, \
     due_date, category, sort_order, created_at, updated_at";

/// 创建待办
pub fn create_todo(conn: &rusqlite::Connection, dto: CreateTodoDto) -> AppResult<Todo> {
    if dto.title.trim().is_empty() {
        return Err(AppError::Validation("标题不能为空".into()));
    }
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let due_date = dto.due_date.as_deref().map(parse_dt).transpose()?;

    let todo = Todo {
        id,
        title: dto.title,
        description: dto.description.unwrap_or_default(),
        priority: dto.priority.unwrap_or(0),
        completed: false,
        completed_at: None,
        due_date,
        category: dto.category.unwrap_or_default(),
        sort_order: 0,
        created_at: now,
        updated_at: now,
    };

    conn.execute(
        "INSERT INTO todos
         (id, title, description, priority, completed, due_date, category, sort_order, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 0, ?5, ?6, ?7, ?8, ?9)",
        params![
            todo.id,
            todo.title,
            todo.description,
            todo.priority,
            todo.due_date.map(|d| d.to_rfc3339()),
            todo.category,
            todo.sort_order,
            todo.created_at.to_rfc3339(),
            todo.updated_at.to_rfc3339(),
        ],
    )?;

    Ok(todo)
}

/// 列表查询：按完成状态/分类过滤，优先级降序 + 截止日期升序
pub fn list_todos(conn: &rusqlite::Connection, filter: TodoFilter) -> AppResult<Vec<Todo>> {
    let mut sql = format!("SELECT {TODO_COLUMNS} FROM todos WHERE deleted_at IS NULL");
    let mut args: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(completed) = filter.completed {
        sql.push_str(" AND completed = ?");
        args.push(Box::new(i64::from(completed)));
    }
    if let Some(ref cat) = filter.category {
        if !cat.is_empty() {
            sql.push_str(" AND category = ?");
            args.push(Box::new(cat.clone()));
        }
    }

    sql.push_str(" ORDER BY completed ASC, priority DESC, due_date ASC, created_at DESC");

    let mut stmt = conn.prepare(&sql)?;
    let arg_refs: Vec<&dyn rusqlite::ToSql> = args.iter().map(std::convert::AsRef::as_ref).collect();
    let rows = stmt.query_map(arg_refs.as_slice(), row_to_todo)?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

/// 按 id 查询单条
fn fetch_todo(conn: &rusqlite::Connection, id: &str) -> AppResult<Option<Todo>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {TODO_COLUMNS} FROM todos WHERE id = ?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = stmt.query(params![id])?;
    match rows.next()? {
        Some(row) => Ok(Some(row_to_todo(row)?)),
        None => Ok(None),
    }
}

/// 更新待办（按 Some 字段更新）
pub fn update_todo(
    conn: &rusqlite::Connection,
    id: &str,
    dto: UpdateTodoDto,
) -> AppResult<Todo> {
    let existing = fetch_todo(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("todo {id}")))?;

    let due_date = dto
        .due_date
        .as_deref()
        .map(parse_dt)
        .transpose()?
        .or(existing.due_date);

    let updated = Todo {
        title: dto.title.unwrap_or(existing.title),
        description: dto.description.unwrap_or(existing.description),
        priority: dto.priority.unwrap_or(existing.priority),
        due_date,
        category: dto.category.unwrap_or(existing.category),
        updated_at: Utc::now(),
        ..existing
    };

    conn.execute(
        "UPDATE todos SET title=?1, description=?2, priority=?3, due_date=?4,
         category=?5, updated_at=?6 WHERE id=?7",
        params![
            updated.title,
            updated.description,
            updated.priority,
            updated.due_date.map(|d| d.to_rfc3339()),
            updated.category,
            updated.updated_at.to_rfc3339(),
            id,
        ],
    )?;

    Ok(updated)
}

/// 勾选/取消完成
pub fn toggle_todo(conn: &rusqlite::Connection, id: &str) -> AppResult<Todo> {
    let existing = fetch_todo(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("todo {id}")))?;

    let now = Utc::now();
    let new_completed = !existing.completed;
    let completed_at = if new_completed { Some(now) } else { None };

    conn.execute(
        "UPDATE todos SET completed=?1, completed_at=?2, updated_at=?3 WHERE id=?4",
        params![
            i64::from(new_completed),
            completed_at.map(|d| d.to_rfc3339()),
            now.to_rfc3339(),
            id,
        ],
    )?;

    Ok(Todo {
        completed: new_completed,
        completed_at,
        updated_at: now,
        ..existing
    })
}

/// 软删除
pub fn delete_todo(conn: &rusqlite::Connection, id: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let n = conn.execute(
        "UPDATE todos SET deleted_at=?1 WHERE id=?2 AND deleted_at IS NULL",
        params![now, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound(format!("todo {id}")));
    }
    Ok(())
}
