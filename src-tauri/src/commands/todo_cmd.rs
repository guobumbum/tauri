//! 待办管理命令 —— 技术设计 4.4 IPC 清单
use tauri::State;

use super::lock_conn;
use crate::db::DbState;
use crate::errors::AppResult;
use crate::models::todo::{CreateTodoDto, Todo, TodoFilter, UpdateTodoDto};
use crate::services::todo_service;

/// 新建待办
#[tauri::command]
pub async fn create_todo(
    payload: CreateTodoDto,
    state: State<'_, DbState>,
) -> AppResult<Todo> {
    let conn = lock_conn(&state)?;
    todo_service::create_todo(&conn, payload)
}

/// 编辑待办
#[tauri::command]
pub async fn update_todo(
    id: String,
    payload: UpdateTodoDto,
    state: State<'_, DbState>,
) -> AppResult<Todo> {
    let conn = lock_conn(&state)?;
    todo_service::update_todo(&conn, &id, payload)
}

/// 删除待办（软删除）
#[tauri::command]
pub async fn delete_todo(id: String, state: State<'_, DbState>) -> AppResult<()> {
    let conn = lock_conn(&state)?;
    todo_service::delete_todo(&conn, &id)
}

/// 待办列表（可按完成状态/分类过滤）
#[tauri::command]
pub async fn list_todos(
    filter: Option<TodoFilter>,
    state: State<'_, DbState>,
) -> AppResult<Vec<Todo>> {
    let conn = lock_conn(&state)?;
    todo_service::list_todos(&conn, filter.unwrap_or_default())
}

/// 勾选完成 / 取消完成
#[tauri::command]
pub async fn toggle_todo(id: String, state: State<'_, DbState>) -> AppResult<Todo> {
    let conn = lock_conn(&state)?;
    todo_service::toggle_todo(&conn, &id)
}
