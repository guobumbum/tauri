//! 应用设置模型 —— 对应 settings KV 表
//! struct 字段 camelCase 序列化，与前端 AppSettings 接口一致。
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(clippy::struct_excessive_bools)] // 设置项含多个独立布尔开关，合理
pub struct AppSettings {
    pub theme: String,
    /// 0=周日, 1=周一
    pub week_start: i64,
    /// 12 或 24
    pub time_format: i64,
    pub auto_start: bool,
    pub minimize_to_tray: bool,
    pub sound_enabled: bool,
    /// 免打扰开始（本地 HH:mm，如 "22:00"），空=不启用
    pub dnd_start: Option<String>,
    /// 免打扰结束（本地 HH:mm，如 "07:00"）
    pub dnd_end: Option<String>,
    /// 自动备份（每天启动时检查）
    pub auto_backup: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            week_start: 1,
            time_format: 24,
            auto_start: false,
            minimize_to_tray: true,
            sound_enabled: true,
            dnd_start: None,
            dnd_end: None,
            auto_backup: true,
        }
    }
}
