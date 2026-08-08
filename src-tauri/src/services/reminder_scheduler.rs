//! 提醒调度器 —— 技术设计 4.1
//! 后台 tokio 线程，每 30 秒轮询 reminders 表；到点触发系统通知 + emit 事件。
//! 启动时立即跑一次，补发过期未触发的提醒（"关了窗也不能漏提醒"是硬指标）。
use std::sync::{Arc, MutexGuard};
use std::time::Duration;

use chrono::{Local, NaiveTime, Utc};
use rusqlite::Connection;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

use crate::db::DbState;
use crate::errors::AppResult;
use crate::models::reminder::ReminderWithEvent;
use crate::services::{reminder_service, settings_service};

/// 轮询间隔（技术设计 4.1：每 30 秒）
const POLL_INTERVAL: Duration = Duration::from_secs(30);

/// 启动提醒调度器：spawn 一个后台线程，内部用 tokio runtime 定时轮询
pub fn start(app: AppHandle) {
    let app = Arc::new(app);
    let app_clone = Arc::clone(&app);

    std::thread::spawn(move || {
        let runtime = match tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
        {
            Ok(rt) => rt,
            Err(e) => {
                log::error!("提醒调度器 runtime 创建失败: {e}");
                return;
            }
        };
        runtime.block_on(async move {
            // 启动时立即补发一次过期未触发的提醒
            if let Err(e) = poll_once(&app_clone) {
                log::warn!("提醒调度器首次轮询失败: {e}");
            }
            loop {
                tokio::time::sleep(POLL_INTERVAL).await;
                if let Err(e) = poll_once(&app_clone) {
                    log::warn!("提醒调度器轮询失败: {e}");
                }
            }
        });
    });
}

/// 单次轮询：查到点未触发的提醒 → 发通知 → emit 事件 → 标记 fired
fn poll_once(app: &AppHandle) -> AppResult<()> {
    let state = app.state::<DbState>();
    let conn = state
        .0
        .lock()
        .map_err(|e| crate::errors::AppError::Database(format!("数据库锁获取失败: {e}")))?;

    let now = Utc::now();
    let due = reminder_service::fetch_due(&conn, now)?;

    for r in due {
        if let Err(e) = fire_notification(app, &conn, &r) {
            log::warn!("提醒触发失败 (id={}): {e}", r.id);
        }
    }

    Ok(())
}

/// 触发单条提醒：系统通知 + emit 到前端 + 标记 fired
/// 免打扰时段内跳过系统通知（仅 emit 到前端，不弹原生通知）
fn fire_notification(
    app: &AppHandle,
    conn: &MutexGuard<'_, Connection>,
    r: &ReminderWithEvent,
) -> AppResult<()> {
    let body = format!("{} 即将开始", r.event_title);

    // 检查免打扰时段
    let dnd_active = is_dnd_active(conn);

    if !dnd_active {
        // 非免打扰：弹系统原生通知
        let _ = app
            .notification()
            .builder()
            .title("日程提醒")
            .body(&body)
            .show();
    }

    // 始终 emit 到前端（应用内提醒弹窗 / Toast，免打扰时仅应用内可见）
    let _ = app.emit("reminder-fired", r);

    // 标记已触发
    reminder_service::mark_fired(conn, &r.id)?;

    log::info!(
        "提醒已触发: {} ({}) 免打扰={}",
        r.event_title,
        r.id,
        dnd_active
    );
    Ok(())
}

/// 判断当前本地时间是否在免打扰时段
fn is_dnd_active(conn: &MutexGuard<'_, Connection>) -> bool {
    let settings = settings_service::get_settings(conn).unwrap_or_default();
    let Some(start) = settings.dnd_start.as_deref() else {
        return false;
    };
    let Some(end) = settings.dnd_end.as_deref() else {
        return false;
    };

    let Ok(start_t) = NaiveTime::parse_from_str(start, "%H:%M") else {
        return false;
    };
    let Ok(end_t) = NaiveTime::parse_from_str(end, "%H:%M") else {
        return false;
    };

    let now = Local::now().time();
    // 跨午夜：如 22:00-07:00
    if start_t > end_t {
        now >= start_t || now < end_t
    } else {
        now >= start_t && now < end_t
    }
}
