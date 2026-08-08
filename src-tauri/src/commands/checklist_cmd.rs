//! 子任务命令 —— 技术设计 4.4 IPC 清单
use tauri::State;

use super::lock_conn;
use crate::db::DbState;
use crate::errors::AppResult;
use crate::models::checklist::{ChecklistItem, CreateChecklistDto, UpdateChecklistDto};
use crate::services::checklist_service;

/// 列出某日程的子任务
#[tauri::command(rename_all = "camelCase")]
pub async fn list_checklist(
    event_id: String,
    state: State<'_, DbState>,
) -> AppResult<Vec<ChecklistItem>> {
    let conn = lock_conn(&state)?;
    checklist_service::list_for_event(&conn, &event_id)
}

/// 创建子任务
#[tauri::command(rename_all = "camelCase")]
pub async fn create_checklist(
    payload: CreateChecklistDto,
    state: State<'_, DbState>,
) -> AppResult<ChecklistItem> {
    let conn = lock_conn(&state)?;
    checklist_service::create(&conn, payload)
}

/// 更新子任务
#[tauri::command(rename_all = "camelCase")]
pub async fn update_checklist(
    id: String,
    payload: UpdateChecklistDto,
    state: State<'_, DbState>,
) -> AppResult<ChecklistItem> {
    let conn = lock_conn(&state)?;
    checklist_service::update(&conn, &id, payload)
}

/// 勾选/取消
#[tauri::command]
pub async fn toggle_checklist(id: String, state: State<'_, DbState>) -> AppResult<ChecklistItem> {
    let conn = lock_conn(&state)?;
    checklist_service::toggle(&conn, &id)
}

/// 删除子任务
#[tauri::command]
pub async fn delete_checklist(id: String, state: State<'_, DbState>) -> AppResult<()> {
    let conn = lock_conn(&state)?;
    checklist_service::delete(&conn, &id)
}
