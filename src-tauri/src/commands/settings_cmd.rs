//! 设置读写命令
use serde_json::Value;
use tauri::State;

use super::lock_conn;
use crate::db::DbState;
use crate::errors::AppResult;
use crate::models::settings::AppSettings;
use crate::services::settings_service;

/// 读取全部设置（合并默认值）
#[tauri::command]
pub async fn get_settings(state: State<'_, DbState>) -> AppResult<AppSettings> {
    let conn = lock_conn(&state)?;
    settings_service::get_settings(&conn)
}

/// 更新单项设置
#[tauri::command]
pub async fn update_setting(
    key: String,
    value: Value,
    state: State<'_, DbState>,
) -> AppResult<()> {
    let conn = lock_conn(&state)?;
    settings_service::update_setting(&conn, &key, &value)
}
