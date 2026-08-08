//! 番茄专注业务逻辑 —— 记录专注会话 + 统计
use chrono::{DateTime, Datelike, Utc};
use rusqlite::{params, Row};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::focus::{DailyStat, FocusSession, FocusStats, LabelStat, StartFocusDto};

fn row_to_session(row: &Row) -> rusqlite::Result<FocusSession> {
    let start_s: String = row.get(2)?;
    let end_s: Option<String> = row.get(3)?;
    let created_s: String = row.get(7)?;
    let parse = |s: &str| DateTime::parse_from_rfc3339(s).ok().map(|d| d.with_timezone(&Utc));
    Ok(FocusSession {
        id: row.get(0)?,
        event_id: row.get(1)?,
        start_time: parse(&start_s).unwrap_or_else(Utc::now),
        end_time: end_s.as_deref().and_then(parse),
        duration_min: row.get(4)?,
        completed: row.get::<_, i64>(5)? != 0,
        label: row.get(6).unwrap_or_default(),
        created_at: parse(&created_s).unwrap_or_else(Utc::now),
    })
}

const SESSION_COLUMNS: &str = "id, event_id, start_time, end_time, duration_min, completed, label, created_at";

/// 开始专注会话
pub fn start_focus(conn: &rusqlite::Connection, dto: StartFocusDto) -> AppResult<FocusSession> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let label = dto.label.unwrap_or_default();
    let session = FocusSession {
        id,
        event_id: dto.event_id,
        start_time: now,
        end_time: None,
        duration_min: Some(dto.duration_min),
        completed: false,
        label,
        created_at: now,
    };
    conn.execute(
        "INSERT INTO focus_sessions (id, event_id, start_time, duration_min, completed, label, created_at)
         VALUES (?1, ?2, ?3, ?4, 0, ?5, ?6)",
        params![
            session.id,
            session.event_id,
            session.start_time.to_rfc3339(),
            dto.duration_min,
            session.label,
            session.created_at.to_rfc3339(),
        ],
    )?;
    Ok(session)
}

/// 结束专注会话
pub fn end_focus(conn: &rusqlite::Connection, id: &str, completed: bool) -> AppResult<FocusSession> {
    let now = Utc::now();
    conn.execute(
        "UPDATE focus_sessions SET end_time=?1, completed=?2 WHERE id=?3 AND end_time IS NULL",
        params![now.to_rfc3339(), i64::from(completed), id],
    )?;
    let mut stmt = conn.prepare(&format!(
        "SELECT {SESSION_COLUMNS} FROM focus_sessions WHERE id=?1"
    ))?;
    let mut rows = stmt.query(params![id])?;
    match rows.next()? {
        Some(row) => Ok(row_to_session(row)?),
        None => Err(AppError::NotFound(format!("focus session {id}"))),
    }
}

/// 统计：今日 + 累计
pub fn get_stats(conn: &rusqlite::Connection) -> AppResult<FocusStats> {
    let now = Utc::now();
    let today_start = now.date_naive().and_hms_opt(0, 0, 0).unwrap_or(now.naive_utc());
    let today_start_utc = DateTime::<Utc>::from_naive_utc_and_offset(today_start, Utc);

    let today: (i32, i32) = conn.query_row(
        "SELECT COALESCE(SUM(duration_min), 0), COUNT(*)
         FROM focus_sessions
         WHERE completed = 1 AND end_time IS NOT NULL AND start_time >= ?1",
        params![today_start_utc.to_rfc3339()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let total: (i32, i32) = conn.query_row(
        "SELECT COALESCE(SUM(duration_min), 0), COUNT(*)
         FROM focus_sessions
         WHERE completed = 1 AND end_time IS NOT NULL",
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    Ok(FocusStats {
        today_minutes: today.0,
        today_count: today.1,
        total_minutes: total.0,
        total_count: total.1,
    })
}

/// 按事项名称分组统计（近 days 天）
pub fn get_label_stats(conn: &rusqlite::Connection, days: u32) -> AppResult<Vec<LabelStat>> {
    let since = Utc::now() - chrono::Duration::days(i64::from(days));
    let mut stmt = conn.prepare(
        "SELECT COALESCE(NULLIF(label, ''), '未分类') as lbl, COALESCE(SUM(duration_min), 0), COUNT(*)
         FROM focus_sessions
         WHERE completed = 1 AND end_time IS NOT NULL AND start_time >= ?1
         GROUP BY lbl
         ORDER BY SUM(duration_min) DESC",
    )?;
    let rows = stmt.query_map(params![since.to_rfc3339()], |row| {
        Ok(LabelStat {
            label: row.get(0)?,
            total_minutes: row.get(1)?,
            count: row.get(2)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}

/// 按日期分组统计（近 days 天）
pub fn get_daily_stats(conn: &rusqlite::Connection, days: u32) -> AppResult<Vec<DailyStat>> {
    let since = Utc::now() - chrono::Duration::days(i64::from(days));
    let mut stmt = conn.prepare(
        "SELECT start_time, COALESCE(SUM(duration_min), 0), COUNT(*)
         FROM focus_sessions
         WHERE completed = 1 AND end_time IS NOT NULL AND start_time >= ?1
         GROUP BY date(start_time)
         ORDER BY date(start_time)",
    )?;
    let rows = stmt.query_map(params![since.to_rfc3339()], |row| {
        let start_s: String = row.get(0)?;
        let date = DateTime::parse_from_rfc3339(&start_s)
            .ok()
            .map(|d| {
                let local = d.with_timezone(&Utc);
                format!("{:04}-{:02}-{:02}", local.year(), local.month(), local.day())
            })
            .unwrap_or_default();
        Ok(DailyStat {
            date,
            total_minutes: row.get(1)?,
            count: row.get(2)?,
        })
    })?;
    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}
