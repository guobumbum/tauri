//! 备份命令 —— 手动备份/列表/恢复/删除
use tauri::{AppHandle, Manager, State};

use super::lock_conn;
use crate::db::DbState;
use crate::errors::{AppError, AppResult};
use crate::services::backup_service;

/// 手动创建备份
#[tauri::command]
pub async fn create_backup(
    app: AppHandle,
    state: State<'_, DbState>,
) -> AppResult<String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(format!("获取数据目录失败: {e}")))?;
    let conn = lock_conn(&state)?;
    backup_service::create_backup(&conn, &app_data_dir)
}

/// 列出所有备份
#[tauri::command]
pub async fn list_backups(app: AppHandle) -> AppResult<Vec<backup_service::BackupInfo>> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(format!("获取数据目录失败: {e}")))?;
    backup_service::list_backups(&app_data_dir)
}

/// 从备份恢复（返回提示，需重启应用生效）
#[tauri::command(rename_all = "camelCase")]
pub async fn restore_backup(
    app: AppHandle,
    backup_filename: String,
) -> AppResult<String> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(format!("获取数据目录失败: {e}")))?;
    backup_service::restore_backup(&app_data_dir, &backup_filename)?;
    Ok("恢复成功，请重启应用".into())
}

/// 删除备份
#[tauri::command(rename_all = "camelCase")]
pub async fn delete_backup(
    app: AppHandle,
    backup_filename: String,
) -> AppResult<()> {
    let app_data_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| AppError::Io(format!("获取数据目录失败: {e}")))?;
    backup_service::delete_backup(&app_data_dir, &backup_filename)
}
