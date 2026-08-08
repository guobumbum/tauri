//! 日程事件模型 —— 技术设计 6.3
//! 时间用 chrono DateTime<Utc>，序列化为 ISO 8601 字符串。
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 日程事件（母事件，重复日程只存母事件 + RRULE）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub id: String,
    pub title: String,
    pub description: String,
    pub location: String,
    pub start_time: DateTime<Utc>,
    /// ISO 8601 UTC，None 表示无结束时间
    pub end_time: Option<DateTime<Utc>>,
    pub all_day: bool,
    pub color: String,
    pub category: String,
    /// RRULE 字符串 (RFC 5545)，None 表示非重复
    pub rrule: Option<String>,
    pub rrule_until: Option<DateTime<Utc>>,
    /// 排除日期列表（ISO 8601 UTC），单实例修改时排除母事件该日期
    pub exdates: Vec<DateTime<Utc>>,
    /// 重复实例编辑时指向母事件
    pub parent_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 重复日程展开后的具体实例（M1 非重复事件也包装为此结构，便于前端统一处理）
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EventInstance {
    pub event: Event,
    /// 该实例的实际开始时间
    pub instance_start: DateTime<Utc>,
    pub instance_end: Option<DateTime<Utc>>,
    pub is_recurring_instance: bool,
}

/// 创建日程入参
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateEventDto {
    pub title: String,
    pub description: Option<String>,
    pub location: Option<String>,
    /// ISO 8601 UTC
    pub start_time: String,
    pub end_time: Option<String>,
    pub all_day: Option<bool>,
    pub color: Option<String>,
    pub category: Option<String>,
    pub rrule: Option<String>,
    /// 提前提醒分钟数列表
    pub reminders: Option<Vec<i32>>,
}

/// 更新日程入参（部分字段）—— 全 Option，按 Some 更新
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateEventDto {
    pub title: Option<String>,
    pub description: Option<String>,
    pub location: Option<String>,
    pub start_time: Option<String>,
    pub end_time: Option<String>,
    pub all_day: Option<bool>,
    pub color: Option<String>,
    pub category: Option<String>,
    pub rrule: Option<String>,
}
