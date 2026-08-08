//! 番茄专注命令
use tauri::State;

use super::lock_conn;
use crate::db::DbState;
use crate::errors::AppResult;
use crate::models::focus::{DailyStat, FocusSession, FocusStats, LabelStat, StartFocusDto};
use crate::services::focus_service;

/// 开始专注
#[tauri::command(rename_all = "camelCase")]
pub async fn start_focus(
    payload: StartFocusDto,
    state: State<'_, DbState>,
) -> AppResult<FocusSession> {
    let conn = lock_conn(&state)?;
    focus_service::start_focus(&conn, payload)
}

/// 结束专注
#[tauri::command(rename_all = "camelCase")]
pub async fn end_focus(
    id: String,
    completed: bool,
    state: State<'_, DbState>,
) -> AppResult<FocusSession> {
    let conn = lock_conn(&state)?;
    focus_service::end_focus(&conn, &id, completed)
}

/// 专注统计（今日 + 累计）
#[tauri::command(rename_all = "camelCase")]
pub async fn get_focus_stats(state: State<'_, DbState>) -> AppResult<FocusStats> {
    let conn = lock_conn(&state)?;
    focus_service::get_stats(&conn)
}

/// 按事项名称分组统计
#[tauri::command(rename_all = "camelCase")]
pub async fn get_label_stats(
    days: Option<u32>,
    state: State<'_, DbState>,
) -> AppResult<Vec<LabelStat>> {
    let conn = lock_conn(&state)?;
    focus_service::get_label_stats(&conn, days.unwrap_or(30))
}

/// 按日期分组统计
#[tauri::command(rename_all = "camelCase")]
pub async fn get_daily_stats(
    days: Option<u32>,
    state: State<'_, DbState>,
) -> AppResult<Vec<DailyStat>> {
    let conn = lock_conn(&state)?;
    focus_service::get_daily_stats(&conn, days.unwrap_or(30))
}
