//! 子任务/清单项模型 —— 技术设计 3.2 checklist_items 表
//! 一条日程下可挂多个待办勾选项
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChecklistItem {
    pub id: String,
    pub event_id: String,
    pub content: String,
    pub completed: bool,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateChecklistDto {
    pub event_id: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateChecklistDto {
    pub content: Option<String>,
    pub completed: Option<bool>,
    pub sort_order: Option<i32>,
}
