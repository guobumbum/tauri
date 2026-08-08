//! 日程 CRUD 命令 —— 技术设计 4.4 IPC 清单
use chrono::Utc;
use tauri::State;

use super::lock_conn;
use crate::db::DbState;
use crate::errors::{AppError, AppResult};
use crate::models::event::{CreateEventDto, Event, EventInstance, UpdateEventDto};
use crate::services::event_service;

fn parse_iso(s: &str) -> AppResult<chrono::DateTime<Utc>> {
    chrono::DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| AppError::Parse(format!("时间解析失败: {e}")))
}

/// 创建日程
#[tauri::command]
pub async fn create_event(
    payload: CreateEventDto,
    state: State<'_, DbState>,
) -> AppResult<Event> {
    if payload.title.trim().is_empty() {
        return Err(AppError::Validation("标题不能为空".into()));
    }
    let conn = lock_conn(&state)?;
    event_service::create_event(&conn, payload)
}

/// 更新日程（部分字段）
#[tauri::command]
pub async fn update_event(
    id: String,
    payload: UpdateEventDto,
    state: State<'_, DbState>,
) -> AppResult<Event> {
    let conn = lock_conn(&state)?;
    event_service::update_event(&conn, &id, payload)
}

/// 删除日程（软删除，支持撤销）
#[tauri::command]
pub async fn delete_event(id: String, state: State<'_, DbState>) -> AppResult<()> {
    let conn = lock_conn(&state)?;
    event_service::delete_event(&conn, &id)
}

/// 恢复软删除的日程（撤销删除）
#[tauri::command]
pub async fn restore_event(id: String, state: State<'_, DbState>) -> AppResult<()> {
    let conn = lock_conn(&state)?;
    event_service::restore_event(&conn, &id)
}

/// 创建单实例修改（重复日程的某一次修改）
/// 母事件加 EXDATE 排除该日期，新建 parent_id 指向母事件的子事件
#[tauri::command]
pub async fn create_event_instance(
    parent_id: String,
    original_start: String,
    payload: UpdateEventDto,
    state: State<'_, DbState>,
) -> AppResult<Event> {
    let conn = lock_conn(&state)?;
    let orig = parse_iso(&original_start)?;
    event_service::create_event_instance(&conn, &parent_id, orig, payload)
}

/// 查询时间范围内的日程（含重复展开，由 service 完成）
#[tauri::command]
pub async fn get_events_in_range(
    start: String,
    end: String,
    tag_id: Option<String>,
    state: State<'_, DbState>,
) -> AppResult<Vec<EventInstance>> {
    let s = parse_iso(&start)?;
    let e = parse_iso(&end)?;
    let conn = lock_conn(&state)?;
    event_service::get_events_in_range(&conn, s, e, tag_id.as_deref())
}

/// 全文搜索日程（FTS5）
#[tauri::command]
pub async fn search_events(
    query: String,
    limit: Option<u32>,
    state: State<'_, DbState>,
) -> AppResult<Vec<Event>> {
    let conn = lock_conn(&state)?;
    event_service::search_events(&conn, &query, limit.unwrap_or(50))
}
