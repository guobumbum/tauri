//! 标签管理命令 —— 标签 CRUD + 日程关联
use tauri::State;

use super::lock_conn;
use crate::db::DbState;
use crate::errors::AppResult;
use crate::models::tag::{CreateTagDto, Tag, UpdateTagDto};
use crate::services::tag_service;

/// 列出全部标签
#[tauri::command]
pub async fn list_tags(state: State<'_, DbState>) -> AppResult<Vec<Tag>> {
    let conn = lock_conn(&state)?;
    tag_service::list_tags(&conn)
}

/// 创建标签
#[tauri::command]
pub async fn create_tag(
    payload: CreateTagDto,
    state: State<'_, DbState>,
) -> AppResult<Tag> {
    let conn = lock_conn(&state)?;
    tag_service::create_tag(&conn, payload)
}

/// 更新标签
#[tauri::command]
pub async fn update_tag(
    id: String,
    payload: UpdateTagDto,
    state: State<'_, DbState>,
) -> AppResult<Tag> {
    let conn = lock_conn(&state)?;
    tag_service::update_tag(&conn, &id, payload)
}

/// 删除标签
#[tauri::command]
pub async fn delete_tag(id: String, state: State<'_, DbState>) -> AppResult<()> {
    let conn = lock_conn(&state)?;
    tag_service::delete_tag(&conn, &id)
}

/// 设置日程的标签（全量覆盖）
#[tauri::command(rename_all = "camelCase")]
pub async fn set_event_tags(
    event_id: String,
    tag_ids: Vec<String>,
    state: State<'_, DbState>,
) -> AppResult<()> {
    let conn = lock_conn(&state)?;
    tag_service::set_event_tags(&conn, &event_id, &tag_ids)
}

/// 查询日程的标签 id 列表
#[tauri::command(rename_all = "camelCase")]
pub async fn get_event_tags(
    event_id: String,
    state: State<'_, DbState>,
) -> AppResult<Vec<String>> {
    let conn = lock_conn(&state)?;
    tag_service::list_tags_for_event(&conn, &event_id)
}
