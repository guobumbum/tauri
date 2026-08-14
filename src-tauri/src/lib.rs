//! richeng Tauri 应用入口 —— 串联数据库、托盘、插件与 IPC 命令
// 启用 pedantic 级别 lint，豁免 Tauri 应用常见的几条噪音规则
#![warn(clippy::pedantic)]
#![allow(clippy::module_name_repetitions)]
#![allow(clippy::must_use_candidate)]
#![allow(clippy::missing_errors_doc)]
#![allow(clippy::missing_panics_doc)]
#![allow(clippy::needless_pass_by_value)]
#![allow(clippy::doc_markdown)] // 中文文档常夹英文术语，backtick 噪音过大

mod commands;
mod db;
mod errors;
mod models;
mod services;
mod tray;

use std::sync::Mutex;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .setup(|app| {
            // 初始化数据库（用户数据目录：{app_data_dir}/richeng/data.db）
            let app_data_dir = app.path().app_data_dir()?;
            let conn = db::init_db(&app_data_dir)?;
            app.manage(db::DbState(Mutex::new(conn)));

            // 天气 API Key 状态：启动时从环境变量播种（setx 持久化的 key 在此生效）
            let seeded_key = std::env::var(services::weather_service::ENV_KEY).ok().filter(|k| !k.is_empty());
            app.manage(services::weather_service::WeatherKeyState(Mutex::new(seeded_key)));

            // 系统托盘常驻
            tray::setup_tray(app)?;

            // 启动提醒调度器（后台线程，关窗后靠托盘进程存活）
            services::reminder_scheduler::start(app.handle().clone());

            // 自动备份：启动时检查，若距上次备份超过 24 小时则自动创建
            let app_handle = app.handle().clone();
            let data_dir = app_data_dir.clone();
            std::thread::spawn(move || {
                auto_backup_if_needed(&app_handle, &data_dir);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::event_cmd::create_event,
            commands::event_cmd::update_event,
            commands::event_cmd::delete_event,
            commands::event_cmd::restore_event,
            commands::event_cmd::create_event_instance,
            commands::event_cmd::get_events_in_range,
            commands::event_cmd::search_events,
            commands::reminder_cmd::get_pending_reminders,
            commands::reminder_cmd::dismiss_reminder,
            commands::reminder_cmd::snooze_reminder,
            commands::settings_cmd::get_settings,
            commands::settings_cmd::update_setting,
            commands::todo_cmd::create_todo,
            commands::todo_cmd::update_todo,
            commands::todo_cmd::delete_todo,
            commands::todo_cmd::list_todos,
            commands::todo_cmd::toggle_todo,
            commands::tag_cmd::list_tags,
            commands::tag_cmd::create_tag,
            commands::tag_cmd::update_tag,
            commands::tag_cmd::delete_tag,
            commands::tag_cmd::set_event_tags,
            commands::tag_cmd::get_event_tags,
            commands::import_export_cmd::export_ics,
            commands::import_export_cmd::import_ics,
            commands::import_export_cmd::export_json,
            commands::import_export_cmd::import_json,
            commands::import_export_cmd::export_csv,
            commands::checklist_cmd::list_checklist,
            commands::checklist_cmd::create_checklist,
            commands::checklist_cmd::update_checklist,
            commands::checklist_cmd::toggle_checklist,
            commands::checklist_cmd::delete_checklist,
            commands::focus_cmd::start_focus,
            commands::focus_cmd::end_focus,
            commands::focus_cmd::get_focus_stats,
            commands::focus_cmd::get_label_stats,
            commands::focus_cmd::get_daily_stats,
            commands::backup_cmd::create_backup,
            commands::backup_cmd::list_backups,
            commands::backup_cmd::restore_backup,
            commands::backup_cmd::delete_backup,
            commands::weather_cmd::get_weather_config,
            commands::weather_cmd::update_weather_config,
            commands::weather_cmd::set_weather_api_key,
            commands::weather_cmd::get_weather,
        ])
        .run(tauri::generate_context!())
        .expect("richeng 应用启动失败");
}

/// 启动时自动备份检查：若开启自动备份且距上次备份超过 24 小时，则创建新备份
fn auto_backup_if_needed(app: &tauri::AppHandle, app_data_dir: &std::path::Path) {
    use tauri::Manager;

    let state = app.state::<db::DbState>();
    let Ok(conn) = state.0.lock() else {
        return;
    };

    // 检查设置是否开启自动备份
    let Ok(settings) = services::settings_service::get_settings(&conn) else {
        return;
    };
    if !settings.auto_backup {
        return;
    }

    // 检查最近备份时间
    let Ok(backups) = services::backup_service::list_backups(app_data_dir) else {
        return;
    };
    if let Some(latest) = backups.first() {
        if let Ok(last_time) = chrono::DateTime::parse_from_rfc3339(&latest.created_at) {
            let elapsed = chrono::Utc::now().signed_duration_since(last_time);
            if elapsed.num_hours() < 24 {
                return; // 不足 24 小时，跳过
            }
        }
    }

    // 创建备份
    if let Err(e) = services::backup_service::create_backup(&conn, app_data_dir) {
        log::warn!("自动备份创建失败: {e}");
    }
}
