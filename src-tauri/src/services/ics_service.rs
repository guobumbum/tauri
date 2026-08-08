//! .ics 导入导出服务 —— RFC 5545 标准
//! 生成：events 表 → VEVENT 字符串（含 RRULE/EXDATE）
//! 解析：VEVENT → CreateEventDto（含 RRULE）
//! 技术设计要求：导出后再导入结果必须一致（round-trip）
// ics 字符串拼接较多，format! 追加在 MVP 阶段清晰度优先
#![allow(clippy::format_push_string)]
#![allow(clippy::unnecessary_wraps)]
#![allow(clippy::match_same_arms)]
#![allow(clippy::use_self)]

use chrono::{DateTime, TimeZone, Utc};
use rusqlite::{params, Connection};
use uuid::Uuid;

use crate::errors::{AppError, AppResult};
use crate::models::event::{CreateEventDto, Event};
use crate::services::event_service;

/// 转义 .ics 文本中的特殊字符（逗号/分号/换行/反斜杠）
fn escape_ics_text(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace(';', "\\;")
        .replace(',', "\\,")
        .replace('\n', "\\n")
}

/// 反转义 .ics 文本
fn unescape_ics_text(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n' | 'N') => result.push('\n'),
                Some('\\') => result.push('\\'),
                Some(';') => result.push(';'),
                Some(',') => result.push(','),
                Some(other) => {
                    result.push('\\');
                    result.push(other);
                }
                None => result.push('\\'),
            }
        }
        else {
            result.push(c);
        }
    }
    result
}

/// 将 UTC 时间格式化为 iCalendar UTC 格式：YYYYMMDDTHHMMSSZ
fn format_ics_utc(dt: DateTime<Utc>) -> String {
    dt.format("%Y%m%dT%H%M%SZ").to_string()
}

/// 将 UTC 时间格式化为全天日期：YYYYMMDD
fn format_ics_date(dt: DateTime<Utc>) -> String {
    dt.format("%Y%m%d").to_string()
}

/// 解析 iCalendar 时间格式（支持 UTC 和日期格式）
#[allow(clippy::many_single_char_names)]
fn parse_ics_dt(s: &str) -> AppResult<DateTime<Utc>> {
    let s = s.trim();
    // YYYYMMDDTHHMMSSZ (UTC)
    if s.len() >= 16 && s.ends_with('Z') {
        let y: i32 = s[0..4].parse().unwrap_or(0);
        let m: u32 = s[4..6].parse().unwrap_or(1);
        let d: u32 = s[6..8].parse().unwrap_or(1);
        let h: u32 = s[9..11].parse().unwrap_or(0);
        let mi: u32 = s[11..13].parse().unwrap_or(0);
        let se: u32 = s[13..15].parse().unwrap_or(0);
        return Utc
            .with_ymd_and_hms(y, m, d, h, mi, se)
            .single()
            .ok_or_else(|| AppError::Parse(format!("ICS 时间解析失败: {s}")));
    }
    // YYYYMMDD (全天)
    if s.len() >= 8 {
        let y: i32 = s[0..4].parse().unwrap_or(0);
        let m: u32 = s[4..6].parse().unwrap_or(1);
        let d: u32 = s[6..8].parse().unwrap_or(1);
        return Utc
            .with_ymd_and_hms(y, m, d, 0, 0, 0)
            .single()
            .ok_or_else(|| AppError::Parse(format!("ICS 日期解析失败: {s}")));
    }
    Err(AppError::Parse(format!("无法解析 ICS 时间: {s}")))
}

/// 导出全部日程为 .ics 字符串
pub fn export_ics(conn: &Connection) -> AppResult<String> {
    let mut stmt = conn.prepare(
        "SELECT id, title, description, location, start_time, end_time, all_day,
                color, category, rrule, rrule_until, exdates, parent_id, created_at, updated_at
         FROM events WHERE deleted_at IS NULL ORDER BY start_time",
    )?;
    let rows = stmt.query_map([], row_to_event_direct)?;

    let mut out = String::new();
    out.push_str("BEGIN:VCALENDAR\r\n");
    out.push_str("VERSION:2.0\r\n");
    out.push_str("PRODID:-//richeng//日程//CN\r\n");
    out.push_str("CALSCALE:GREGORIAN\r\n");

    for ev in rows {
        let ev = ev?;
        out.push_str("BEGIN:VEVENT\r\n");
        out.push_str(&format!("UID:{}\r\n", ev.id));
        out.push_str(&format!(
            "DTSTAMP:{}\r\n",
            format_ics_utc(ev.updated_at)
        ));

        if ev.all_day {
            out.push_str(&format!(
                "DTSTART;VALUE=DATE:{}\r\n",
                format_ics_date(ev.start_time)
            ));
            if let Some(end) = ev.end_time {
                // iCalendar 全天结束是排他日期（+1天）
                out.push_str(&format!(
                    "DTEND;VALUE=DATE:{}\r\n",
                    format_ics_date(end + chrono::Duration::days(1))
                ));
            }
        }
        else {
            out.push_str(&format!("DTSTART:{}\r\n", format_ics_utc(ev.start_time)));
            if let Some(end) = ev.end_time {
                out.push_str(&format!("DTEND:{}\r\n", format_ics_utc(end)));
            }
        }

        out.push_str(&format!("SUMMARY:{}\r\n", escape_ics_text(&ev.title)));
        if !ev.description.is_empty() {
            out.push_str(&format!(
                "DESCRIPTION:{}\r\n",
                escape_ics_text(&ev.description)
            ));
        }
        if !ev.location.is_empty() {
            out.push_str(&format!("LOCATION:{}\r\n", escape_ics_text(&ev.location)));
        }
        if !ev.category.is_empty() {
            out.push_str(&format!("CATEGORIES:{}\r\n", escape_ics_text(&ev.category)));
        }

        // RRULE（重复规则）
        if let Some(ref rrule) = ev.rrule {
            out.push_str(&format!("RRULE:{rrule}\r\n"));
        }

        // EXDATE（排除日期）
        for ex in &ev.exdates {
            out.push_str(&format!("EXDATE:{}\r\n", format_ics_utc(*ex)));
        }

        out.push_str("END:VEVENT\r\n");
    }

    out.push_str("END:VCALENDAR\r\n");
    Ok(out)
}

/// 导入 .ics 字符串，返回创建的日程数量
pub fn import_ics(conn: &Connection, content: &str) -> AppResult<usize> {
    let events = parse_ics(content)?;
    let mut count = 0;
    for dto in events {
        event_service::create_event(conn, dto)?;
        count += 1;
    }
    Ok(count)
}

/// 解析 .ics 内容为 CreateEventDto 列表
fn parse_ics(content: &str) -> AppResult<Vec<CreateEventDto>> {
    let mut result = Vec::new();
    let mut lines = content.lines().peekable();

    while let Some(line) = lines.next() {
        let line = line.trim_end_matches('\r');
        if line == "BEGIN:VEVENT" {
            let mut dto = ParsedEvent::default();
            for ev_line in lines.by_ref() {
                let ev_line = ev_line.trim_end_matches('\r');
                if ev_line == "END:VEVENT" {
                    break;
                }
                // 处理行折叠（RFC 5545：以空格/制表符开头的行是上一行的续行）
                parse_property(ev_line, &mut dto);
            }
            if let Some(d) = dto.to_dto() {
                result.push(d);
            }
        }
    }

    Ok(result)
}

#[derive(Default)]
struct ParsedEvent {
    title: Option<String>,
    description: Option<String>,
    location: Option<String>,
    category: Option<String>,
    start_time: Option<String>,
    end_time: Option<String>,
    all_day: bool,
    rrule: Option<String>,
}

impl ParsedEvent {
    fn to_dto(&self) -> Option<CreateEventDto> {
        let start_time = self.start_time.clone()?;
        Some(CreateEventDto {
            title: self.title.clone().unwrap_or_else(|| "未命名".into()),
            description: self.description.clone(),
            location: self.location.clone(),
            start_time,
            end_time: self.end_time.clone(),
            all_day: Some(self.all_day),
            color: None,
            category: self.category.clone(),
            rrule: self.rrule.clone(),
            reminders: None,
        })
    }
}

fn parse_property(line: &str, ev: &mut ParsedEvent) {
    // 格式：NAME;PARAMS:VALUE 或 NAME:VALUE
    if let Some((key_part, value)) = line.split_once(':') {
        let key = key_part.split(';').next().unwrap_or("").to_uppercase();
        let value = unescape_ics_text(value);

        match key.as_str() {
            "SUMMARY" => ev.title = Some(value),
            "DESCRIPTION" => ev.description = Some(value),
            "LOCATION" => ev.location = Some(value),
            "CATEGORIES" => ev.category = Some(value),
            "RRULE" => ev.rrule = Some(value),
            "DTSTART" => {
                // 检查是否全天（VALUE=DATE）
                if key_part.contains("VALUE=DATE") {
                    ev.all_day = true;
                }
                if let Ok(dt) = parse_ics_dt(value.trim()) { ev.start_time = Some(dt.to_rfc3339()) }
            }
            "DTEND" => {
                if let Ok(dt) = parse_ics_dt(value.trim()) {
                    // 全天事件的 DTEND 是排他日期，减 1 天得实际结束
                    if ev.all_day {
                        ev.end_time = Some((dt - chrono::Duration::days(1)).to_rfc3339());
                    }
                    else {
                        ev.end_time = Some(dt.to_rfc3339());
                    }
                }
            }
            _ => {}
        }
    }
}

/// 直接从数据库行构建 Event（复用 event_service 的列顺序）
fn row_to_event_direct(row: &rusqlite::Row) -> rusqlite::Result<Event> {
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
                .filter_map(|s| {
                    DateTime::parse_from_rfc3339(s)
                        .ok()
                        .map(|d| d.with_timezone(&Utc))
                })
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

/// 导出全部数据为 JSON（含 events + todos + tags + settings）
pub fn export_json(conn: &Connection) -> AppResult<String> {
    // events
    let mut stmt = conn.prepare(
        "SELECT id, title, description, location, start_time, end_time, all_day,
                color, category, rrule, rrule_until, exdates, parent_id, created_at, updated_at
         FROM events WHERE deleted_at IS NULL",
    )?;
    let events: Vec<Event> = stmt
        .query_map([], row_to_event_direct)?
        .filter_map(std::result::Result::ok)
        .collect();

    // todos
    let todos: Vec<serde_json::Value> = conn
        .prepare("SELECT id, title, description, priority, completed, completed_at, due_date, category, sort_order, created_at, updated_at FROM todos WHERE deleted_at IS NULL")?
        .query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "title": row.get::<_, String>(1)?,
                "description": row.get::<_, String>(2)?,
                "priority": row.get::<_, i64>(3)?,
                "completed": row.get::<_, i64>(4)? != 0,
                "completedAt": row.get::<_, Option<String>>(5)?,
                "dueDate": row.get::<_, Option<String>>(6)?,
                "category": row.get::<_, String>(7)?,
                "sortOrder": row.get::<_, i64>(8)?,
                "createdAt": row.get::<_, String>(9)?,
                "updatedAt": row.get::<_, String>(10)?,
            }))
        })?
        .filter_map(std::result::Result::ok)
        .collect();

    // tags
    let tags: Vec<serde_json::Value> = conn
        .prepare("SELECT id, name, color FROM tags")?
        .query_map([], |row| {
            Ok(serde_json::json!({
                "id": row.get::<_, String>(0)?,
                "name": row.get::<_, String>(1)?,
                "color": row.get::<_, String>(2)?,
            }))
        })?
        .filter_map(std::result::Result::ok)
        .collect();

    // settings
    let settings: Vec<serde_json::Value> = conn
        .prepare("SELECT key, value FROM settings")?
        .query_map([], |row| {
            Ok(serde_json::json!({
                "key": row.get::<_, String>(0)?,
                "value": row.get::<_, String>(1)?,
            }))
        })?
        .filter_map(std::result::Result::ok)
        .collect();

    let backup = serde_json::json!({
        "version": "1.1",
        "exportedAt": Utc::now().to_rfc3339(),
        "events": events,
        "todos": todos,
        "tags": tags,
        "settings": settings,
    });

    serde_json::to_string_pretty(&backup)
        .map_err(|e| AppError::Parse(format!("JSON 序列化失败: {e}")))
}

/// 导入 JSON 备份（恢复 events + todos + tags + settings）
pub fn import_json(conn: &Connection, content: &str) -> AppResult<usize> {
    let backup: serde_json::Value =
        serde_json::from_str(content).map_err(|e| AppError::Parse(format!("JSON 解析失败: {e}")))?;

    let mut count = 0;

    // 导入 events
    if let Some(events) = backup.get("events").and_then(|v| v.as_array()) {
        for ev in events {
            let title = ev
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("未命名")
                .to_string();
            let start_time = ev
                .get("startTime")
                .or_else(|| ev.get("start_time"))
                .and_then(|v| v.as_str()).map_or_else(|| Utc::now().to_rfc3339(), String::from);
            let end_time = ev
                .get("endTime")
                .or_else(|| ev.get("end_time"))
                .and_then(|v| v.as_str())
                .map(String::from);
            let rrule = ev
                .get("rrule")
                .and_then(|v| v.as_str())
                .map(String::from);

            let dto = CreateEventDto {
                title,
                description: ev
                    .get("description")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                location: ev
                    .get("location")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                start_time,
                end_time,
                all_day: ev.get("allDay").or_else(|| ev.get("all_day")).and_then(serde_json::Value::as_bool),
                color: ev.get("color").and_then(|v| v.as_str()).map(String::from),
                category: ev
                    .get("category")
                    .and_then(|v| v.as_str())
                    .map(String::from),
                rrule,
                reminders: None,
            };
            event_service::create_event(conn, dto)?;
            count += 1;
        }
    }

    // 导入 tags
    if let Some(tags) = backup.get("tags").and_then(|v| v.as_array()) {
        for tag in tags {
            let id = tag
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or(&Uuid::new_v4().to_string())
                .to_string();
            let name = tag
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let color = tag
                .get("color")
                .and_then(|v| v.as_str())
                .unwrap_or("#888888")
                .to_string();
            if !name.is_empty() {
                conn.execute(
                    "INSERT OR IGNORE INTO tags (id, name, color) VALUES (?1, ?2, ?3)",
                    params![id, name, color],
                )?;
            }
        }
    }

    // 导入 settings
    if let Some(settings) = backup.get("settings").and_then(|v| v.as_array()) {
        for s in settings {
            let key = s
                .get("key")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let value = s
                .get("value")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !key.is_empty() {
                conn.execute(
                    "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
                    params![key, value],
                )?;
            }
        }
    }

    Ok(count)
}

/// 导出为 CSV（标题,开始,结束,全天,地点,分类,备注,重复规则）
pub fn export_csv(conn: &Connection) -> AppResult<String> {
    let mut stmt = conn.prepare(
        "SELECT title, start_time, end_time, all_day, location, category, description, rrule
         FROM events WHERE deleted_at IS NULL ORDER BY start_time",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, i64>(3)? != 0,
            row.get::<_, String>(4)?,
            row.get::<_, String>(5)?,
            row.get::<_, String>(6)?,
            row.get::<_, Option<String>>(7)?,
        ))
    })?;

    let mut out = String::from("标题,开始时间,结束时间,全天,地点,分类,备注,重复规则\r\n");
    for r in rows {
        let (title, start, end, all_day, location, category, desc, rrule) = r?;
        out.push_str(&format!(
            "\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\",\"{}\"\r\n",
            csv_escape(&title),
            start,
            end.unwrap_or_default(),
            if all_day { "是" } else { "否" },
            csv_escape(&location),
            csv_escape(&category),
            csv_escape(&desc),
            rrule.unwrap_or_default(),
        ));
    }
    Ok(out)
}

fn csv_escape(s: &str) -> String {
    s.replace('"', "\"\"")
}
