//! 提醒管理命令 —— 技术设计 4.4 IPC 清单
use chrono::Utc;
use tauri::State;

use super::lock_conn;
use crate::db::DbState;
use crate::errors::AppResult;
use crate::models::reminder::ReminderWithEvent;
use crate::services::reminder_service;

/// 查询未来待触发的提醒（前端展示"下一个提醒"用）
#[tauri::command]
pub async fn get_pending_reminders(
    limit: Option<u32>,
    state: State<'_, DbState>,
) -> AppResult<Vec<ReminderWithEvent>> {
    let conn = lock_conn(&state)?;
    reminder_service::fetch_upcoming(&conn, Utc::now(), limit.unwrap_or(5))
}

/// 标记提醒已处理（不再触发）
#[tauri::command]
pub async fn dismiss_reminder(id: String, state: State<'_, DbState>) -> AppResult<()> {
    let conn = lock_conn(&state)?;
    reminder_service::dismiss(&conn, &id)
}

/// 稍后再提醒：推迟 delay_min 分钟后重新触发
#[tauri::command]
pub async fn snooze_reminder(
    id: String,
    delay_min: i32,
    state: State<'_, DbState>,
) -> AppResult<()> {
    if delay_min <= 0 {
        return Err(crate::errors::AppError::Validation(
            "推迟分钟数必须大于 0".into(),
        ));
    }
    let conn = lock_conn(&state)?;
    reminder_service::snooze(&conn, &id, delay_min)
}
