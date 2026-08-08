//! 导入导出命令 —— 技术设计 4.4 IPC 清单
//! 导出：返回内容字符串，前端用 Tauri dialog/writeFile 保存
//! 导入：接收文件内容字符串，返回导入数量
use tauri::State;

use super::lock_conn;
use crate::db::DbState;
use crate::errors::AppResult;
use crate::services::ics_service;

/// 导出全部日程为 .ics 字符串
#[tauri::command]
pub async fn export_ics(state: State<'_, DbState>) -> AppResult<String> {
    let conn = lock_conn(&state)?;
    ics_service::export_ics(&conn)
}

/// 导入 .ics 内容（字符串），返回导入条数
#[tauri::command]
pub async fn import_ics(content: String, state: State<'_, DbState>) -> AppResult<usize> {
    let conn = lock_conn(&state)?;
    ics_service::import_ics(&conn, &content)
}

/// 导出全部数据为 JSON 字符串（含 events + todos + tags + settings）
#[tauri::command]
pub async fn export_json(state: State<'_, DbState>) -> AppResult<String> {
    let conn = lock_conn(&state)?;
    ics_service::export_json(&conn)
}

/// 导入 JSON 备份内容，返回导入条数
#[tauri::command]
pub async fn import_json(content: String, state: State<'_, DbState>) -> AppResult<usize> {
    let conn = lock_conn(&state)?;
    ics_service::import_json(&conn, &content)
}

/// 导出全部日程为 CSV 字符串
#[tauri::command]
pub async fn export_csv(state: State<'_, DbState>) -> AppResult<String> {
    let conn = lock_conn(&state)?;
    ics_service::export_csv(&conn)
}
