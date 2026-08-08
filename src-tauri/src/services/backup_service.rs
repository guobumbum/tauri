//! 备份服务 —— 手动/自动备份到用户数据目录，保留最近 N 份
//! 备份为 SQLite 数据库文件的副本（WAL 模式下用 VACUUM INTO 生成干净副本）
use std::path::{Path, PathBuf};

use chrono::Utc;
use rusqlite::Connection;

use crate::errors::{AppError, AppResult};

/// 备份保留份数
const MAX_BACKUPS: usize = 10;

/// 获取备份目录：{app_data_dir}/backups/
pub fn backup_dir(app_data_dir: &Path) -> PathBuf {
    app_data_dir.join("backups")
}

/// 备份文件命名：richeng-backup-YYYYMMDD-HHMMSS.db
fn backup_filename() -> String {
    format!(
        "richeng-backup-{}.db",
        Utc::now().format("%Y%m%d-%H%M%S")
    )
}

/// 列出已有备份文件（按时间降序）
pub fn list_backups(app_data_dir: &Path) -> AppResult<Vec<BackupInfo>> {
    let dir = backup_dir(app_data_dir);
    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut backups: Vec<BackupInfo> = Vec::new();
    for entry in std::fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "db") {
            let filename = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string();
            let size = entry.metadata()?.len();
            let modified = entry.metadata()?.modified()?;
            let modified_str: String = modified
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| {
                    chrono::DateTime::<chrono::Utc>::from_timestamp(
                        i64::try_from(d.as_secs()).unwrap_or(0),
                        0,
                    )
                        .map(|dt| dt.to_rfc3339())
                        .unwrap_or_default()
                })
                .unwrap_or_default();
            backups.push(BackupInfo {
                filename,
                path: path.to_string_lossy().to_string(),
                size_bytes: size,
                created_at: modified_str,
            });
        }
    }

    // 按创建时间降序（新→旧）
    backups.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(backups)
}

/// 创建备份（手动或自动触发）
/// 用 SQLite VACUUM INTO 生成干净副本（避免 WAL 不一致）
pub fn create_backup(conn: &Connection, app_data_dir: &Path) -> AppResult<String> {
    let dir = backup_dir(app_data_dir);
    std::fs::create_dir_all(&dir)?;

    let filename = backup_filename();
    let dest = dir.join(&filename);
    let dest_str = dest.to_string_lossy().replace('\'', "''");

    // VACUUM INTO 生成独立干净副本
    conn.execute_batch(&format!("VACUUM INTO '{dest_str}'"))
        .map_err(|e| AppError::Database(format!("备份失败: {e}")))?;

    // 清理超出保留份数的旧备份
    cleanup_old_backups(&dir)?;

    log::info!("备份已创建: {}", dest.display());
    Ok(filename)
}

/// 从指定备份文件恢复（覆盖当前数据库——实际由调用方重启应用生效）
pub fn restore_backup(app_data_dir: &Path, backup_filename: &str) -> AppResult<PathBuf> {
    let dir = backup_dir(app_data_dir);
    let source = dir.join(backup_filename);
    if !source.exists() {
        return Err(AppError::NotFound(format!("备份文件不存在: {backup_filename}")));
    }

    let db_path = app_data_dir.join("data.db");
    // 恢复：先备份当前库（防万一），再覆盖
    if db_path.exists() {
        let pre_restore = app_data_dir.join("data.pre-restore.db");
        let _ = std::fs::remove_file(&pre_restore);
        std::fs::rename(&db_path, &pre_restore)?;
    }
    // 复制备份文件到 data.db
    std::fs::copy(&source, &db_path)?;

    log::info!("已从备份恢复: {backup_filename}");
    Ok(db_path)
}

/// 删除指定备份
pub fn delete_backup(app_data_dir: &Path, backup_filename: &str) -> AppResult<()> {
    let path = backup_dir(app_data_dir).join(backup_filename);
    if !path.exists() {
        return Err(AppError::NotFound(format!("备份文件不存在: {backup_filename}")));
    }
    std::fs::remove_file(&path)?;
    Ok(())
}

/// 清理超出保留份数的旧备份
#[allow(clippy::redundant_closure_for_method_calls)]
fn cleanup_old_backups(dir: &Path) -> AppResult<()> {
    let mut backups: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|x| x == "db"))
        .map(|e| e.path())
        .collect();

    if backups.len() <= MAX_BACKUPS {
        return Ok(());
    }

    // 按修改时间升序（旧→新），删除最旧的
    backups.sort_by_key(|p| {
        std::fs::metadata(p)
            .and_then(|m| m.modified())
            .ok()
    });

    let to_remove = backups.len().saturating_sub(MAX_BACKUPS);
    for path in backups.iter().take(to_remove) {
        let _ = std::fs::remove_file(path);
    }

    Ok(())
}

/// 备份信息（前端展示用）
#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInfo {
    pub filename: String,
    pub path: String,
    pub size_bytes: u64,
    pub created_at: String,
}
