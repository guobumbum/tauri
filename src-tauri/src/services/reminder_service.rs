//! 提醒业务逻辑 —— DAO 查询 + 标记/重排队
//! 调度器调用此处的查询获取待触发提醒，触发后标记 fired。
use chrono::{DateTime, Utc};
use rusqlite::{params, Row};
use uuid::Uuid;

use crate::errors::AppResult;
use crate::models::reminder::{Reminder, ReminderWithEvent};

#[allow(dead_code)] // 保留：未来查询原始 reminder 行时使用
fn row_to_reminder(row: &Row) -> rusqlite::Result<Reminder> {
    let trigger_s: String = row.get(2)?;
    let created_s: String = row.get(5)?;
    let parse = |s: &str| DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Utc));
    Ok(Reminder {
        id: row.get(0)?,
        event_id: row.get(1)?,
        trigger_at: parse(&trigger_s).unwrap_or_else(Utc::now),
        offset_min: row.get(3)?,
        fired: row.get::<_, i64>(4)? != 0,
        created_at: parse(&created_s).unwrap_or_else(Utc::now),
    })
}

fn row_to_reminder_with_event(row: &Row) -> rusqlite::Result<ReminderWithEvent> {
    // 列顺序: r.id(0), r.event_id(1), r.trigger_at(2), r.offset_min(3), r.fired(4),
    //         e.title(5), e.color(6), e.start_time(7)
    let trigger_s: String = row.get(2)?;
    let start_s: String = row.get(7)?;
    let parse = |s: &str| DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Utc));
    Ok(ReminderWithEvent {
        id: row.get(0)?,
        event_id: row.get(1)?,
        trigger_at: parse(&trigger_s).unwrap_or_else(Utc::now),
        offset_min: row.get(3)?,
        fired: row.get::<_, i64>(4)? != 0,
        event_title: row.get(5)?,
        event_color: row.get(6)?,
        event_start: parse(&start_s).unwrap_or_else(Utc::now),
    })
}

/// 查询已到点未触发的提醒（trigger_at <= now 且 fired=0）。
/// 用于调度器轮询 + 启动时过期补发。
pub fn fetch_due(conn: &rusqlite::Connection, now: DateTime<Utc>) -> AppResult<Vec<ReminderWithEvent>> {
    let mut stmt = conn.prepare(
        "SELECT r.id, r.event_id, r.trigger_at, r.offset_min, r.fired,
                e.title, e.color, e.start_time
         FROM reminders r
         JOIN events e ON e.id = r.event_id
         WHERE r.fired = 0 AND r.trigger_at <= ?1
           AND e.deleted_at IS NULL
         ORDER BY r.trigger_at",
    )?;
    let rows = stmt.query_map(params![now.to_rfc3339()], row_to_reminder_with_event)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

/// 查询未来窗口内待触发的提醒（用于前端展示"下一个提醒"）。
pub fn fetch_upcoming(
    conn: &rusqlite::Connection,
    from: DateTime<Utc>,
    limit: u32,
) -> AppResult<Vec<ReminderWithEvent>> {
    let mut stmt = conn.prepare(
        "SELECT r.id, r.event_id, r.trigger_at, r.offset_min, r.fired,
                e.title, e.color, e.start_time
         FROM reminders r
         JOIN events e ON e.id = r.event_id
         WHERE r.fired = 0 AND r.trigger_at > ?1
           AND e.deleted_at IS NULL
         ORDER BY r.trigger_at
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![from.to_rfc3339(), limit], row_to_reminder_with_event)?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

/// 标记提醒已触发
pub fn mark_fired(conn: &rusqlite::Connection, id: &str) -> AppResult<()> {
    conn.execute(
        "UPDATE reminders SET fired = 1 WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

/// snooze：把已到点提醒的 trigger_at 推迟 delay_min 分钟，重置 fired=0
pub fn snooze(conn: &rusqlite::Connection, id: &str, delay_min: i32) -> AppResult<()> {
    let new_trigger = Utc::now() + chrono::Duration::minutes(i64::from(delay_min));
    conn.execute(
        "UPDATE reminders SET trigger_at = ?1, fired = 0 WHERE id = ?2",
        params![new_trigger.to_rfc3339(), id],
    )?;
    Ok(())
}

/// dismiss（标记 fired=1，等同 mark_fired，语义化别名）
pub fn dismiss(conn: &rusqlite::Connection, id: &str) -> AppResult<()> {
    mark_fired(conn, id)
}

/// 为日程创建提醒记录（event_service 创建/更新日程时调用）
#[allow(dead_code)]
pub fn create_for_event(
    conn: &rusqlite::Connection,
    event_id: &str,
    event_start: DateTime<Utc>,
    offset_min: i32,
) -> AppResult<()> {
    let id = Uuid::new_v4().to_string();
    let trigger = event_start - chrono::Duration::minutes(i64::from(offset_min));
    conn.execute(
        "INSERT INTO reminders (id, event_id, trigger_at, offset_min, fired)
         VALUES (?1, ?2, ?3, ?4, 0)",
        params![id, event_id, trigger.to_rfc3339(), offset_min],
    )?;
    Ok(())
}
