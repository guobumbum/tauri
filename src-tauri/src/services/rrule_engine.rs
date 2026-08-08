//! RRULE 解析与展开引擎 —— 技术设计 4.2
//! 支持 RFC 5545 子集：FREQ、INTERVAL、BYDAY、BYMONTHDAY、COUNT、UNTIL
//! 重复日程只存母事件 + RRULE 字符串，查询时按窗口展开，不预生成实例。
use chrono::{DateTime, Datelike, Duration, TimeZone, Utc, Weekday};

use crate::errors::{AppError, AppResult};

/// RRULE 频率
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freq {
    Daily,
    Weekly,
    Monthly,
    Yearly,
}

/// 解析后的 RRULE
#[derive(Debug, Clone)]
pub struct RRule {
    pub freq: Freq,
    pub interval: u32,
    /// BYDAY: 0=周一 … 6=周日（空=不限）
    pub by_day: Vec<Weekday>,
    /// BYMONTHDAY: 每月第几天（空=不限）
    pub by_month_day: Vec<u32>,
    /// COUNT: 总实例数上限
    pub count: Option<u32>,
    /// UNTIL: 截止时间 UTC
    pub until: Option<DateTime<Utc>>,
}

impl RRule {
    /// 解析 RRULE 字符串，如 "FREQ=WEEKLY;INTERVAL=2;BYDAY=MO,WE,FR;COUNT=10"
    #[allow(clippy::many_single_char_names)]
    pub fn parse(s: &str) -> AppResult<Self> {
        let s = s.trim().trim_start_matches("RRULE:");
        let mut freq = None;
        let mut interval = 1;
        let mut by_day = Vec::new();
        let mut by_month_day = Vec::new();
        let mut count = None;
        let mut until = None;

        for part in s.split(';') {
            let part = part.trim();
            if let Some((k, v)) = part.split_once('=') {
                let k = k.trim().to_uppercase();
                let v = v.trim();
                match k.as_str() {
                    "FREQ" => {
                        freq = Some(match v.to_uppercase().as_str() {
                            "DAILY" => Freq::Daily,
                            "WEEKLY" => Freq::Weekly,
                            "MONTHLY" => Freq::Monthly,
                            "YEARLY" => Freq::Yearly,
                            _ => {
                                return Err(AppError::Parse(format!(
                                    "不支持的 FREQ: {v}"
                                )))
                            }
                        });
                    }
                    "INTERVAL" => {
                        interval = v.parse().map_err(|_| {
                            AppError::Parse(format!("INTERVAL 无效: {v}"))
                        })?;
                        if interval == 0 {
                            return Err(AppError::Parse("INTERVAL 不能为 0".into()));
                        }
                    }
                    "BYDAY" => {
                        for d in v.split(',') {
                            by_day.push(parse_weekday(d.trim())?);
                        }
                    }
                    "BYMONTHDAY" => {
                        for d in v.split(',') {
                            by_month_day.push(
                                d.trim()
                                    .parse()
                                    .map_err(|_| {
                                        AppError::Parse(format!("BYMONTHDAY 无效: {d}"))
                                    })?,
                            );
                        }
                    }
                    "COUNT" => {
                        count = Some(v.parse().map_err(|_| {
                            AppError::Parse(format!("COUNT 无效: {v}"))
                        })?);
                    }
                    "UNTIL" => {
                        until = Some(parse_dt(v)?);
                    }
                    _ => {
                        // 忽略未知字段（MVP 子集之外，如 BYMONTH 等不报错）
                    }
                }
            }
        }

        let freq = freq.ok_or_else(|| AppError::Parse("RRULE 缺少 FREQ".into()))?;

        Ok(RRule {
            freq,
            interval,
            by_day,
            by_month_day,
            count,
            until,
        })
    }
}

fn parse_weekday(s: &str) -> AppResult<Weekday> {
    // 支持可选前缀数字（如 1MO），MVP 子集忽略序号取星期
    let s = s.trim_start_matches(|c: char| c.is_ascii_digit());
    match s.to_uppercase().as_str() {
        "MO" => Ok(Weekday::Mon),
        "TU" => Ok(Weekday::Tue),
        "WE" => Ok(Weekday::Wed),
        "TH" => Ok(Weekday::Thu),
        "FR" => Ok(Weekday::Fri),
        "SA" => Ok(Weekday::Sat),
        "SU" => Ok(Weekday::Sun),
        _ => Err(AppError::Parse(format!("无效的星期: {s}"))),
    }
}

#[allow(clippy::many_single_char_names)]
fn parse_dt(s: &str) -> AppResult<DateTime<Utc>> {
    // 支持 RFC 3339 或 iCalendar 基本格式 YYYYMMDDTHHMMSSZ
    if let Ok(d) = DateTime::parse_from_rfc3339(s) {
        return Ok(d.with_timezone(&Utc));
    }
    // 尝试 iCalendar 格式
    let trimmed = s.trim_end_matches('Z');
    if trimmed.len() >= 8 {
        let y: i32 = trimmed[0..4].parse().unwrap_or(0);
        let m: u32 = trimmed[4..6].parse().unwrap_or(1);
        let d: u32 = trimmed[6..8].parse().unwrap_or(1);
        let (h, mi, se) = if trimmed.len() >= 15 {
            (
                trimmed[9..11].parse().unwrap_or(0),
                trimmed[11..13].parse().unwrap_or(0),
                trimmed[13..15].parse().unwrap_or(0),
            )
        } else {
            (0, 0, 0)
        };
        return Utc
            .with_ymd_and_hms(y, m, d, h, mi, se)
            .single()
            .ok_or_else(|| AppError::Parse(format!("UNTIL 解析失败: {trimmed}")));
    }
    Err(AppError::Parse(format!("UNTIL 解析失败: {s}")))
}

/// 在给定时间窗口 [window_start, window_end] 内展开重复日程实例。
/// 母事件本身的开始时间作为 DTSTART（序列起点）。
/// exdates 为排除日期列表（与实例开始时间比较，只比较日期部分）。
///
/// 实现策略：逐日推进，对每个候选日判断是否落在当前 FREQ 周期 + 满足 BYDAY/BYMONTHDAY。
/// 逐日推进对窗口展开（周/月）性能足够，COUNT/UNTIL 控制总数。
pub fn expand(
    dtstart: DateTime<Utc>,
    rule: &RRule,
    exdates: &[DateTime<Utc>],
    window_start: DateTime<Utc>,
    window_end: DateTime<Utc>,
) -> Vec<DateTime<Utc>> {
    let mut results = Vec::new();
    let mut count = 0u32;

    // 优化：从 dtstart 与 window_start 的较晚者开始
    let mut current = dtstart;
    // 安全上限
    let max_iterations = 100_000;

    for _ in 0..max_iterations {
        // COUNT 上限
        if let Some(c) = rule.count {
            if count >= c {
                break;
            }
        }
        // UNTIL 检查
        if let Some(u) = rule.until {
            if current > u {
                break;
            }
        }
        // 窗口右边界（已超出则停止；COUNT/UNTIL 约束的窗口外实例不需要）
        if current > window_end {
            break;
        }

        // 判断 current 是否在有效周期内 + 满足 BYDAY/BYMONTHDAY
        if in_same_period(dtstart, current, rule)
            && matches_byday(rule, current)
            && matches_bymonthday(rule, current, dtstart)
        {
            count += 1;
            // 窗口内 + 未被 EXDATE 排除才收集
            if current >= window_start && !is_excluded(current, exdates) {
                results.push(current);
            }
        }

        // 逐日推进，保留时分秒
        current += Duration::days(1);
    }

    results
}

/// 判断 current 是否与 dtstart 处于同一个有效 FREQ 周期。
/// 例如 FREQ=WEEKLY;INTERVAL=2 表示每 2 周一个周期，current 必须落在其中一周。
fn in_same_period(dtstart: DateTime<Utc>, current: DateTime<Utc>, rule: &RRule) -> bool {
    match rule.freq {
        Freq::Daily => {
            // INTERVAL 天为一个周期
            let days = (current.date_naive() - dtstart.date_naive()).num_days();
            days % i64::from(rule.interval) == 0
        }
        Freq::Weekly => {
            let days = (current.date_naive() - dtstart.date_naive()).num_days();
            if days < 0 {
                return false;
            }
            // 周差（向下取整）：每 7 天一周
            let weeks = days / 7;
            // 周差能被 INTERVAL 整除，说明在有效周期内
            // 注意：周内任意日都算（BYDAY 进一步过滤）
            weeks % i64::from(rule.interval) == 0
        }
        Freq::Monthly => {
            // 同月判断 + INTERVAL 个月对齐
            let months_diff = (current.year() - dtstart.year()) * 12
                + (i32::try_from(current.month()).unwrap_or(0)
                    - i32::try_from(dtstart.month()).unwrap_or(0));
            months_diff >= 0 && months_diff % i32::try_from(rule.interval).unwrap_or(1) == 0
        }
        Freq::Yearly => {
            let years_diff = current.year() - dtstart.year();
            // 年差对齐 + 月份与 dtstart 相同
            years_diff >= 0
                && years_diff % i32::try_from(rule.interval).unwrap_or(1) == 0
                && current.month() == dtstart.month()
        }
    }
}

/// 判断是否符合 BYDAY 约束（空 = 符合）
fn matches_byday(rule: &RRule, dt: DateTime<Utc>) -> bool {
    if rule.by_day.is_empty() {
        return true;
    }
    rule.by_day.contains(&dt.weekday())
}

/// 判断是否符合 BYMONTHDAY 约束。
/// 空 BYMONTHDAY 时：Monthly/Yearly 只在 dtstart 同日触发（处理 2/29 边界），
/// Daily/Weekly 空 BYMONTHDAY 则全通过（由 FREQ 周期约束控制）。
fn matches_bymonthday(rule: &RRule, dt: DateTime<Utc>, dtstart: DateTime<Utc>) -> bool {
    if rule.by_month_day.is_empty() {
        // 仅 Monthly/Yearly 需要约束到 dtstart 的日
        if !matches!(rule.freq, Freq::Monthly | Freq::Yearly) {
            return true;
        }
        let target_day = dtstart.day();
        let max_day = days_in_month(dt.year(), dt.month());
        // dtstart 日 <= 当月天数：精确匹配；否则匹配当月最后一天
        if target_day <= max_day {
            return dt.day() == target_day;
        }
        return dt.day() == max_day;
    }
    rule.by_month_day.contains(&dt.day())
}

/// 判断实例是否被 EXDATE 排除（只比较日期部分）
fn is_excluded(dt: DateTime<Utc>, exdates: &[DateTime<Utc>]) -> bool {
    exdates.iter().any(|ex| {
        ex.year() == dt.year() && ex.month() == dt.month() && ex.day() == dt.day()
    })
}

/// 某年某月的天数（处理 2 月 29 闰年边界）
fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        // 4/6/9/11 及其他默认 30 天
        _ => 30,
    }
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn utc(y: i32, m: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(y, m, d, h, mi, 0).unwrap()
    }

    #[test]
    fn test_daily() {
        let rule = RRule::parse("FREQ=DAILY;COUNT=5").unwrap();
        let start = utc(2026, 1, 1, 9, 0);
        let win_start = utc(2026, 1, 1, 0, 0);
        let win_end = utc(2026, 1, 10, 23, 59);
        let instances = expand(start, &rule, &[], win_start, win_end);
        assert_eq!(instances.len(), 5);
        assert_eq!(instances[0], start);
        assert_eq!(instances[4], utc(2026, 1, 5, 9, 0));
    }

    #[test]
    fn test_weekly_byday() {
        let rule = RRule::parse("FREQ=WEEKLY;BYDAY=MO,WE,FR;COUNT=6").unwrap();
        let start = utc(2026, 1, 5, 10, 0); // 周一
        let win_start = utc(2026, 1, 1, 0, 0);
        let win_end = utc(2026, 1, 31, 23, 59);
        let instances = expand(start, &rule, &[], win_start, win_end);
        // 1/5(一) 1/7(三) 1/9(五) 1/12(一) 1/14(三) 1/16(五) = 6 个
        assert_eq!(instances.len(), 6);
        assert_eq!(instances[0].weekday(), Weekday::Mon);
        assert_eq!(instances[1].weekday(), Weekday::Wed);
        assert_eq!(instances[2].weekday(), Weekday::Fri);
    }

    #[test]
    fn test_monthly() {
        let rule = RRule::parse("FREQ=MONTHLY;COUNT=3").unwrap();
        let start = utc(2026, 1, 15, 14, 0);
        let win_start = utc(2026, 1, 1, 0, 0);
        let win_end = utc(2026, 6, 30, 23, 59);
        let instances = expand(start, &rule, &[], win_start, win_end);
        assert_eq!(instances.len(), 3);
        assert_eq!(instances[0], utc(2026, 1, 15, 14, 0));
        assert_eq!(instances[1], utc(2026, 2, 15, 14, 0));
        assert_eq!(instances[2], utc(2026, 3, 15, 14, 0));
    }

    #[test]
    fn test_until() {
        let rule = RRule::parse("FREQ=DAILY;UNTIL=20260105T235959Z").unwrap();
        let start = utc(2026, 1, 1, 9, 0);
        let win_start = utc(2026, 1, 1, 0, 0);
        let win_end = utc(2026, 12, 31, 23, 59);
        let instances = expand(start, &rule, &[], win_start, win_end);
        assert_eq!(instances.len(), 5); // 1/1 ~ 1/5
    }

    #[test]
    fn test_exdate() {
        let rule = RRule::parse("FREQ=DAILY;COUNT=5").unwrap();
        let start = utc(2026, 1, 1, 9, 0);
        let exdates = vec![utc(2026, 1, 3, 9, 0)]; // 排除 1/3
        let win_start = utc(2026, 1, 1, 0, 0);
        let win_end = utc(2026, 1, 10, 23, 59);
        let instances = expand(start, &rule, &exdates, win_start, win_end);
        assert_eq!(instances.len(), 4); // 5 - 1 排除
        assert!(!instances.iter().any(|d| d.day() == 3));
    }

    #[test]
    fn test_feb_29_leap_year() {
        // 2月29日年度重复：非闰年应落到 2/28
        let rule = RRule::parse("FREQ=YEARLY;COUNT=2").unwrap();
        let start = utc(2024, 2, 29, 9, 0); // 2024 闰年
        let win_start = utc(2024, 1, 1, 0, 0);
        let win_end = utc(2026, 12, 31, 23, 59);
        let instances = expand(start, &rule, &[], win_start, win_end);
        assert_eq!(instances.len(), 2);
        assert_eq!(instances[0], utc(2024, 2, 29, 9, 0));
        // 2025 非闰年，2/29 不存在，应落到 2/28
        assert_eq!(instances[1], utc(2025, 2, 28, 9, 0));
    }

    #[test]
    fn test_window_filter() {
        // 窗口外的不返回
        let rule = RRule::parse("FREQ=DAILY;COUNT=100").unwrap();
        let start = utc(2026, 1, 1, 9, 0);
        let win_start = utc(2026, 1, 3, 0, 0);
        let win_end = utc(2026, 1, 5, 23, 59);
        let instances = expand(start, &rule, &[], win_start, win_end);
        assert_eq!(instances.len(), 3); // 1/3, 1/4, 1/5
    }

    #[test]
    fn test_interval() {
        let rule = RRule::parse("FREQ=DAILY;INTERVAL=2;COUNT=5").unwrap();
        let start = utc(2026, 1, 1, 9, 0);
        let win_start = utc(2026, 1, 1, 0, 0);
        let win_end = utc(2026, 1, 31, 23, 59);
        let instances = expand(start, &rule, &[], win_start, win_end);
        assert_eq!(instances.len(), 5);
        assert_eq!(instances[0], utc(2026, 1, 1, 9, 0));
        assert_eq!(instances[1], utc(2026, 1, 3, 9, 0));
        assert_eq!(instances[4], utc(2026, 1, 9, 9, 0));
    }

    #[test]
    fn test_monthly_bymonthday() {
        let rule = RRule::parse("FREQ=MONTHLY;BYMONTHDAY=1,15;COUNT=4").unwrap();
        let start = utc(2026, 1, 1, 9, 0);
        let win_start = utc(2026, 1, 1, 0, 0);
        let win_end = utc(2026, 3, 31, 23, 59);
        let instances = expand(start, &rule, &[], win_start, win_end);
        // 1/1, 1/15, 2/1, 2/15 = 4
        assert_eq!(instances.len(), 4);
        assert_eq!(instances[0].day(), 1);
        assert_eq!(instances[1].day(), 15);
    }
}
