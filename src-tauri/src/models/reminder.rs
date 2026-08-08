//! 提醒模型 —— 技术设计 3.2 reminders 表
//! 提醒调度器（M4）基于此表轮询触发系统通知。
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)] // 完整模型，调度器当前用 ReminderWithEvent，此结构留作后续查询
pub struct Reminder {
    pub id: String,
    pub event_id: String,
    /// 实际触发时间 UTC
    pub trigger_at: DateTime<Utc>,
    /// 提前分钟数（用于重建）
    pub offset_min: i32,
    pub fired: bool,
    pub created_at: DateTime<Utc>,
}

/// 调度器/通知用：提醒 + 关联日程标题（join 查询结果）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReminderWithEvent {
    pub id: String,
    pub event_id: String,
    pub trigger_at: DateTime<Utc>,
    pub offset_min: i32,
    pub fired: bool,
    /// 关联日程标题（触发通知时用）
    pub event_title: String,
    /// 关联日程颜色
    pub event_color: String,
    /// 关联日程开始时间（冗余，便于前端跳转）
    pub event_start: DateTime<Utc>,
}
