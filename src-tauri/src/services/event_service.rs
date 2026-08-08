//! 日程业务逻辑 —— CRUD + 范围查询 + RRULE 展开 + 单实例修改
use chrono::{DateTime, Datelike, Duration, Utc};
use rusqlite::{params, Connection, Row};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::event::{CreateEventDto, Event, EventInstance, UpdateEventDto};
use crate::services::rrule_engine;

/// 默认日程颜色（与技术设计 events.color 默认值一致）
const DEFAULT_COLOR: &str = "#4F8EF7";

/// 解析 ISO 8601 字符串为 UTC DateTime
fn parse_dt(s: &str) -> AppResult<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc))
        .map_err(|e| AppError::Parse(format!("时间解析失败: {e}")))
}

/// 数据库行 -> Event
fn row_to_event(row: &Row) -> rusqlite::Result<Event> {
    let start_s: String = row.get(4)?;
    let end_s: Option<String> = row.get(5)?;
    let rrule_until_s: Option<String> = row.get(10)?;
    let exdates_s: Option<String> = row.get(11)?;
    let created_s: String = row.get(13)?;
    let updated_s: String = row.get(14)?;

    let parse = |s: &str| -> Option<DateTime<Utc>> {
        DateTime::parse_from_rfc3339(s)
            .ok()
            .map(|d| d.with_timezone(&Utc))
    };

    let exdates: Vec<DateTime<Utc>> = exdates_s
        .as_deref()
        .and_then(|s| serde_json::from_str::<Vec<String>>(s).ok())
        .map(|v| {
            v.iter()
                .filter_map(|s| DateTime::parse_from_rfc3339(s).ok().map(|d| d.with_timezone(&Utc)))
                .collect()
        })
        .unwrap_or_default();

    Ok(Event {
        id: row.get(0)?,
        title: row.get(1)?,
        description: row.get(2)?,
        location: row.get(3)?,
        start_time: parse(&start_s).unwrap_or_else(Utc::now),
        end_time: end_s.as_deref().and_then(parse),
        all_day: row.get::<_, i64>(6)? != 0,
        color: row.get(7)?,
        category: row.get(8)?,
        rrule: row.get(9)?,
        rrule_until: rrule_until_s.as_deref().and_then(parse),
        exdates,
        parent_id: row.get(12)?,
        created_at: parse(&created_s).unwrap_or_else(Utc::now),
        updated_at: parse(&updated_s).unwrap_or_else(Utc::now),
    })
}

/// 查询用的全字段 SQL 片段
const EVENT_COLUMNS: &str = "id, title, description, location, start_time, end_time, \
     all_day, color, category, rrule, rrule_until, exdates, parent_id, created_at, updated_at";

/// 创建日程（生成 UUID v4，写 events 表 + 可选 reminders）
pub fn create_event(conn: &Connection, dto: CreateEventDto) -> AppResult<Event> {
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let start_time = parse_dt(&dto.start_time)?;
    let end_time = dto.end_time.as_deref().map(parse_dt).transpose()?;

    let event = Event {
        id,
        title: dto.title,
        description: dto.description.unwrap_or_default(),
        location: dto.location.unwrap_or_default(),
        start_time,
        end_time,
        all_day: dto.all_day.unwrap_or(false),
        color: dto.color.unwrap_or_else(|| DEFAULT_COLOR.into()),
        category: dto.category.unwrap_or_default(),
        rrule: dto.rrule,
        rrule_until: None,
        exdates: Vec::new(),
        parent_id: None,
        created_at: now,
        updated_at: now,
    };

    conn.execute(
        "INSERT INTO events
         (id, title, description, location, start_time, end_time, all_day, color,
          category, rrule, exdates, parent_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, NULL, ?12, ?13)",
        params![
            event.id,
            event.title,
            event.description,
            event.location,
            event.start_time.to_rfc3339(),
            event.end_time.map(|d| d.to_rfc3339()),
            i64::from(event.all_day),
            event.color,
            event.category,
            event.rrule,
            "[]",
            event.created_at.to_rfc3339(),
            event.updated_at.to_rfc3339(),
        ],
    )?;

    // 提醒记录（M4 接入调度器；M1 仅落表）
    if let Some(offsets) = dto.reminders {
        for off in offsets {
            let rid = Uuid::new_v4().to_string();
            let trigger = start_time - Duration::minutes(off.into());
            conn.execute(
                "INSERT INTO reminders (id, event_id, trigger_at, offset_min, fired)
                 VALUES (?1, ?2, ?3, ?4, 0)",
                params![rid, event.id, trigger.to_rfc3339(), off],
            )?;
        }
    }

    Ok(event)
}

/// 按时间范围查询日程（含重复展开 + 单实例修改合并）。
/// tag_id 非空时按标签过滤（join event_tags）。
/// 重复日程按窗口展开 RRULE，不预生成实例（技术设计 4.2）。
pub fn get_events_in_range(
    conn: &Connection,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
    tag_id: Option<&str>,
) -> AppResult<Vec<EventInstance>> {
    let tag_clause = if tag_id.is_some() {
        " JOIN event_tags et ON et.event_id = events.id AND et.tag_id = ?3"
    } else {
        ""
    };

    // 拉取所有母事件（parent_id IS NULL）：含窗口内非重复 + 所有重复母事件
    // 重复母事件 start_time 可能在窗口外，需额外拉取 rrule 非空的
    let sql = format!(
        "SELECT {EVENT_COLUMNS} FROM events{tag_clause}
         WHERE deleted_at IS NULL AND parent_id IS NULL
           AND (
             (start_time < ?1 AND (end_time IS NULL OR end_time > ?2))
             OR rrule IS NOT NULL
           )
         ORDER BY start_time"
    );
    let mut stmt = conn.prepare(&sql)?;

    let rows = if let Some(tid) = tag_id {
        stmt.query_map(
            params![end.to_rfc3339(), start.to_rfc3339(), tid],
            row_to_event,
        )?
    } else {
        stmt.query_map(
            params![end.to_rfc3339(), start.to_rfc3339()],
            row_to_event,
        )?
    };

    let mut out = Vec::new();
    for r in rows {
        let ev = r?;
        if let Some(ref rrule_str) = ev.rrule {
            // 重复日程：展开 RRULE
            if let Ok(rule) = rrule_engine::RRule::parse(rrule_str) {
                let instances = rrule_engine::expand(
                    ev.start_time,
                    &rule,
                    &ev.exdates,
                    start,
                    end,
                );
                for inst_start in instances {
                    let duration = ev.end_time.map(|e| e - ev.start_time);
                    let inst_end = duration.map(|d| inst_start + d);
                    out.push(EventInstance {
                        instance_start: inst_start,
                        instance_end: inst_end,
                        is_recurring_instance: true,
                        event: ev.clone(),
                    });
                }
            }
        } else {
            // 非重复日程：单实例
            out.push(EventInstance {
                instance_start: ev.start_time,
                instance_end: ev.end_time,
                is_recurring_instance: false,
                event: ev,
            });
        }
    }

    // 合并单实例修改（parent_id 指向母事件的子事件）
    let mod_sql = format!(
        "SELECT {EVENT_COLUMNS} FROM events
         WHERE deleted_at IS NULL AND parent_id IS NOT NULL
           AND start_time < ?1 AND (end_time IS NULL OR end_time > ?2)"
    );
    let mut mod_stmt = conn.prepare(&mod_sql)?;
    let mod_rows = mod_stmt.query_map(
        params![end.to_rfc3339(), start.to_rfc3339()],
        row_to_event,
    )?;
    for r in mod_rows {
        let ev = r?;
        out.push(EventInstance {
            instance_start: ev.start_time,
            instance_end: ev.end_time,
            is_recurring_instance: true,
            event: ev,
        });
    }

    // 按开始时间排序
    out.sort_by_key(|i| i.instance_start);
    Ok(out)
}

/// 按 id 查询单条
pub fn fetch_event(conn: &Connection, id: &str) -> AppResult<Option<Event>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {EVENT_COLUMNS} FROM events WHERE id = ?1 AND deleted_at IS NULL"
    ))?;
    let mut rows = stmt.query(params![id])?;
    match rows.next()? {
        Some(row) => Ok(Some(row_to_event(row)?)),
        None => Ok(None),
    }
}

/// 更新日程（按 Some 字段更新，软覆盖）
pub fn update_event(conn: &Connection, id: &str, dto: UpdateEventDto) -> AppResult<Event> {
    let existing = fetch_event(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("event {id}")))?;

    let start_time = dto
        .start_time
        .as_deref()
        .map(parse_dt)
        .transpose()?
        .unwrap_or(existing.start_time);
    let end_time = dto
        .end_time
        .as_deref()
        .map(parse_dt)
        .transpose()?
        .or(existing.end_time);

    let updated = Event {
        title: dto.title.unwrap_or(existing.title),
        description: dto.description.unwrap_or(existing.description),
        location: dto.location.unwrap_or(existing.location),
        start_time,
        end_time,
        all_day: dto.all_day.unwrap_or(existing.all_day),
        color: dto.color.unwrap_or(existing.color),
        category: dto.category.unwrap_or(existing.category),
        rrule: dto.rrule.or(existing.rrule),
        updated_at: Utc::now(),
        ..existing
    };

    conn.execute(
        "UPDATE events SET title=?1, description=?2, location=?3, start_time=?4,
         end_time=?5, all_day=?6, color=?7, category=?8, rrule=?9, updated_at=?10
         WHERE id=?11",
        params![
            updated.title,
            updated.description,
            updated.location,
            updated.start_time.to_rfc3339(),
            updated.end_time.map(|d| d.to_rfc3339()),
            i64::from(updated.all_day),
            updated.color,
            updated.category,
            updated.rrule,
            updated.updated_at.to_rfc3339(),
            id,
        ],
    )?;

    Ok(updated)
}

/// 软删除（技术设计：deleted_at，支持撤销/回收站）
pub fn delete_event(conn: &Connection, id: &str) -> AppResult<()> {
    let now = Utc::now().to_rfc3339();
    let n = conn.execute(
        "UPDATE events SET deleted_at=?1 WHERE id=?2 AND deleted_at IS NULL",
        params![now, id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound(format!("event {id}")));
    }
    Ok(())
}

/// 恢复软删除的日程（撤销删除）
pub fn restore_event(conn: &Connection, id: &str) -> AppResult<()> {
    let n = conn.execute(
        "UPDATE events SET deleted_at=NULL WHERE id=?1 AND deleted_at IS NOT NULL",
        params![id],
    )?;
    if n == 0 {
        return Err(AppError::NotFound(format!("event {id} (或未处于删除状态)")));
    }
    Ok(())
}

/// 给母事件添加 EXDATE（排除某次实例，用于单实例修改）
pub fn add_exdate(conn: &Connection, parent_id: &str, date: DateTime<Utc>) -> AppResult<()> {
    let parent = fetch_event(conn, parent_id)?
        .ok_or_else(|| AppError::NotFound(format!("event {parent_id}")))?;
    let mut exdates = parent.exdates;
    if !exdates.iter().any(|d| {
        d.year() == date.year() && d.month() == date.month() && d.day() == date.day()
    }) {
        exdates.push(date);
    }
    let exdates_json = serde_json::to_string(
        &exdates.iter().map(chrono::DateTime::to_rfc3339).collect::<Vec<_>>(),
    )
    .map_err(|e| AppError::Parse(format!("exdates 序列化失败: {e}")))?;
    conn.execute(
        "UPDATE events SET exdates=?1 WHERE id=?2",
        params![exdates_json, parent_id],
    )?;
    Ok(())
}

/// 创建单实例修改：复制母事件为独立子事件，parent_id 指向母事件，
/// 母事件加 EXDATE 排除该日期（技术设计 4.2）。
pub fn create_event_instance(
    conn: &Connection,
    parent_id: &str,
    original_start: DateTime<Utc>,
    dto: UpdateEventDto,
) -> AppResult<Event> {
    let parent = fetch_event(conn, parent_id)?
        .ok_or_else(|| AppError::NotFound(format!("event {parent_id}")))?;

    // 母事件加 EXDATE
    add_exdate(conn, parent_id, original_start)?;

    // 创建子事件（独立记录，parent_id 指向母事件）
    let id = Uuid::new_v4().to_string();
    let now = Utc::now();
    let start_time = dto
        .start_time
        .as_deref()
        .map(parse_dt)
        .transpose()?
        .unwrap_or(original_start);
    let end_time = dto
        .end_time
        .as_deref()
        .map(parse_dt)
        .transpose()?
        .or(parent.end_time.map(|e| e + (start_time - parent.start_time)));

    let instance = Event {
        id,
        title: dto.title.unwrap_or(parent.title),
        description: dto.description.unwrap_or(parent.description),
        location: dto.location.unwrap_or(parent.location),
        start_time,
        end_time,
        all_day: dto.all_day.unwrap_or(parent.all_day),
        color: dto.color.unwrap_or(parent.color),
        category: dto.category.unwrap_or(parent.category),
        rrule: None, // 子事件不重复
        rrule_until: None,
        exdates: Vec::new(),
        parent_id: Some(parent_id.into()),
        created_at: now,
        updated_at: now,
    };

    conn.execute(
        "INSERT INTO events
         (id, title, description, location, start_time, end_time, all_day, color,
          category, rrule, exdates, parent_id, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL, ?10, ?11, ?12, ?13)",
        params![
            instance.id,
            instance.title,
            instance.description,
            instance.location,
            instance.start_time.to_rfc3339(),
            instance.end_time.map(|d| d.to_rfc3339()),
            i64::from(instance.all_day),
            instance.color,
            instance.category,
            "[]",
            parent_id,
            instance.created_at.to_rfc3339(),
            instance.updated_at.to_rfc3339(),
        ],
    )?;

    Ok(instance)
}

/// 全文搜索日程 —— trigram FTS5 + LIKE 子串匹配
/// 对中文友好：支持任意长度的子串搜索（如"支部会议"匹配"准备党支部会议"）
/// 返回未软删除的日程，按开始时间降序（近期优先），限制条数。
pub fn search_events(conn: &Connection, query: &str, limit: u32) -> AppResult<Vec<Event>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let pattern = format!("%{q}%");

    let sql = format!(
        "SELECT {EVENT_COLUMNS} FROM events
         WHERE rowid IN (
             SELECT rowid FROM events_fts
             WHERE title LIKE ?1 OR description LIKE ?1 OR category LIKE ?1
         )
           AND deleted_at IS NULL
         ORDER BY start_time DESC
         LIMIT ?2"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![pattern, limit], row_to_event)?;

    let mut out = Vec::new();
    for r in rows {
        out.push(r?);
    }
    Ok(out)
}
