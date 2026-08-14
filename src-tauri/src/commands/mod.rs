//! IPC 命令层 —— 技术设计 4.3
//! 只做：参数校验、调用 service、序列化返回。不写业务逻辑。
pub mod backup_cmd;
pub mod checklist_cmd;
pub mod event_cmd;
pub mod focus_cmd;
pub mod import_export_cmd;
pub mod reminder_cmd;
pub mod settings_cmd;
pub mod tag_cmd;
pub mod todo_cmd;
pub mod weather_cmd;

use std::sync::{MutexGuard};

use rusqlite::Connection;
use tauri::State;

use crate::db::DbState;
use crate::errors::AppError;

/// 获取数据库连接锁（单写入连接互斥，技术设计铁律 7）
pub fn lock_conn<'a>(
    state: &'a State<'_, DbState>,
) -> Result<MutexGuard<'a, Connection>, AppError> {
    state
        .0
        .lock()
        .map_err(|e| AppError::Database(format!("数据库锁获取失败: {e}")))
}
