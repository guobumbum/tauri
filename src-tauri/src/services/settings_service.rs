//! 设置业务逻辑 —— KV 表读写
//! settings 表为 key-value 字符串存储；此处聚合为 AppSettings 结构体返回前端。
use rusqlite::{params, Connection};

use crate::errors::AppResult;
use crate::models::settings::AppSettings;

/// 读取全部设置并合并默认值
pub fn get_settings(conn: &Connection) -> AppResult<AppSettings> {
    let mut s = AppSettings::default();
    let mut stmt = conn.prepare("SELECT key, value FROM settings")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;

    for r in rows {
        let (k, v) = r?;
        match k.as_str() {
            "theme" => s.theme = v,
            "weekStart" => s.week_start = v.parse().unwrap_or(1),
            "timeFormat" => s.time_format = v.parse().unwrap_or(24),
            "autoStart" => s.auto_start = v == "true",
            "minimizeToTray" => s.minimize_to_tray = v == "true",
            "soundEnabled" => s.sound_enabled = v == "true",
            "dndStart" => s.dnd_start = if v.is_empty() { None } else { Some(v) },
            "dndEnd" => s.dnd_end = if v.is_empty() { None } else { Some(v) },
            "autoBackup" => s.auto_backup = v == "true",
            _ => {}
        }
    }
    Ok(s)
}

/// 更新单项设置（value 统一存为字符串）
pub fn update_setting(
    conn: &Connection,
    key: &str,
    value: &serde_json::Value,
) -> AppResult<()> {
    let v = match value {
        serde_json::Value::Bool(b) => b.to_string(),
        serde_json::Value::Number(n) => n.to_string(),
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    };

    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, v],
    )?;

    if key == "theme" || key == "weekStart" || key == "timeFormat" {
        log::info!("设置已更新: {key} = {v}");
    }
    Ok(())
}
