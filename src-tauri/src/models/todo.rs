//! 待办模型 —— 技术设计 3.2 todos 表
//! 独立于日程的任务清单，无时间待办 + 优先级。
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Todo {
    pub id: String,
    pub title: String,
    pub description: String,
    /// 0=无, 1=低, 2=中, 3=高
    pub priority: i32,
    pub completed: bool,
    pub completed_at: Option<DateTime<Utc>>,
    pub due_date: Option<DateTime<Utc>>,
    pub category: String,
    pub sort_order: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// 创建待办入参
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateTodoDto {
    pub title: String,
    pub description: Option<String>,
    pub priority: Option<i32>,
    pub due_date: Option<String>,
    pub category: Option<String>,
}

/// 更新待办入参（部分字段）
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTodoDto {
    pub title: Option<String>,
    pub description: Option<String>,
    pub priority: Option<i32>,
    pub due_date: Option<String>,
    pub category: Option<String>,
}

/// 列表查询过滤条件
#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct TodoFilter {
    /// null=全部, true=已完成, false=未完成
    pub completed: Option<bool>,
    /// 按分类过滤
    pub category: Option<String>,
}
