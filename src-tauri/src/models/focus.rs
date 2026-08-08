//! 番茄专注模型 —— 技术设计 3.2 focus_sessions 表
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusSession {
    pub id: String,
    pub event_id: Option<String>,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub duration_min: Option<i32>,
    pub completed: bool,
    /// 专注事项名称（如"写文档"、"复习英语"）
    pub label: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StartFocusDto {
    pub event_id: Option<String>,
    pub duration_min: i32,
    /// 专注事项名称
    pub label: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusStats {
    pub today_minutes: i32,
    pub today_count: i32,
    pub total_minutes: i32,
    pub total_count: i32,
}

/// 按事项名称分组的统计
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LabelStat {
    pub label: String,
    pub total_minutes: i32,
    pub count: i32,
}

/// 按日期分组的统计
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyStat {
    pub date: String,
    pub total_minutes: i32,
    pub count: i32,
}
