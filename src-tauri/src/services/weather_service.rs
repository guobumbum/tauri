//! 天气业务逻辑 —— 可选增强（v1.0 MVP 之外）
//!
//! 设计要点：
//! - API Key 通过环境变量 `RICHENG_WEATHER_API_KEY` 提供（用户显式设置，setx 持久化）。
//!   后端读取后绝不回传前端，仅返回 apiKeySet 布尔。
//! - HTTP 由后端发起（ureq 轻量客户端），避开 webview CORS，且 key 不进前端。
//! - 断网/API 失败时返回 AppError::Network，前端优雅降级，不影响核心日程闭环。
//! - 数据来源：和风天气 QWeather 新版 API（/weather/v1/daily/{lat}/{lon}）。
//!   新版直接用经纬度查询，无需 GeoAPI 城市搜索。
use std::sync::Mutex;

use rusqlite::{params, Connection};
use serde::Deserialize;

use crate::errors::{AppError, AppResult};
use crate::models::weather::{UpdateWeatherConfig, WeatherConfig, WeatherDaily, WeatherForDate};

/// API Key 进程内状态（启动时从环境变量播种；set_weather_api_key 更新）
#[derive(Default)]
pub struct WeatherKeyState(pub Mutex<Option<String>>);

/// 环境变量名（setx 持久化于此）
pub const ENV_KEY: &str = "RICHENG_WEATHER_API_KEY";

const DEFAULT_API_HOST: &str = "devapi.qweather.com";

/// 天气 API 基址。新版 API 路径为 /weather/v1/daily/{lat}/{lon}
fn weather_daily_url(api_host: &str, lat: f64, lon: f64) -> String {
    let host = if api_host.is_empty() {
        DEFAULT_API_HOST
    } else {
        api_host
    };
    // 经纬度保留两位小数（文档要求）
    format!("https://{host}/weather/v1/daily/{lat:.2}/{lon:.2}")
}

/// 读取 API Key（进程内状态）
pub fn get_api_key(state: &WeatherKeyState) -> Option<String> {
    state.0.lock().ok().and_then(|g| g.clone())
}

/// 设置 API Key：更新进程内状态 + setx 持久化到用户环境变量 + 当前进程 env 立即生效
pub fn set_api_key(state: &WeatherKeyState, key: &str) -> AppResult<()> {
    let key = key.trim();
    if key.is_empty() {
        return Err(AppError::Validation("API Key 不能为空".into()));
    }
    if let Ok(mut guard) = state.0.lock() {
        *guard = Some(key.to_string());
    }
    std::env::set_var(ENV_KEY, key);

    #[cfg(target_os = "windows")]
    {
        let status = std::process::Command::new("setx")
            .arg(ENV_KEY)
            .arg(key)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
        if let Err(e) = status {
            log::warn!("setx 持久化 API Key 失败（进程内仍生效）: {e}");
        }
    }
    Ok(())
}

// ============ 配置读写（settings KV 表，weather* 前缀）============

pub fn get_config(conn: &Connection, key_state: &WeatherKeyState) -> AppResult<WeatherConfig> {
    let mut cfg = read_config_raw(conn)?;
    cfg.api_key_set = get_api_key(key_state).is_some();
    Ok(cfg)
}

fn read_config_raw(conn: &Connection) -> AppResult<WeatherConfig> {
    let mut cfg = WeatherConfig::default();
    let mut stmt = conn.prepare("SELECT key, value FROM settings WHERE key LIKE 'weather%'")?;
    let rows = stmt.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;
    for r in rows {
        let (k, v) = r?;
        match k.as_str() {
            "weatherEnabled" => cfg.enabled = v == "true",
            "weatherLat" => cfg.lat = v.parse().ok(),
            "weatherLon" => cfg.lon = v.parse().ok(),
            "weatherLocationName" => cfg.location_name = v,
            "weatherApiHost" => cfg.api_host = v,
            // 兼容旧字段（清理）
            _ => {}
        }
    }
    Ok(cfg)
}

fn set_kv(conn: &Connection, key: &str, value: &str) -> AppResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value],
    )?;
    Ok(())
}

pub fn update_config(
    conn: &Connection,
    key_state: &WeatherKeyState,
    dto: UpdateWeatherConfig,
) -> AppResult<WeatherConfig> {
    if let Some(v) = dto.enabled {
        set_kv(conn, "weatherEnabled", if v { "true" } else { "false" })?;
    }
    if let Some(v) = dto.lat {
        set_kv(conn, "weatherLat", &v.to_string())?;
    }
    if let Some(v) = dto.lon {
        set_kv(conn, "weatherLon", &v.to_string())?;
    }
    if let Some(v) = dto.location_name {
        set_kv(conn, "weatherLocationName", &v)?;
    }
    if let Some(v) = dto.api_host {
        set_kv(conn, "weatherApiHost", &v)?;
    }
    let mut cfg = read_config_raw(conn)?;
    cfg.api_key_set = get_api_key(key_state).is_some();
    Ok(cfg)
}

// ============ 和风新版 API 调用 ============

/// 获取某日天气：查询每日预报（最多 10 天），匹配选中日期
pub fn fetch_weather(
    date_local: &str,
    lat: f64,
    lon: f64,
    location_name: &str,
    api_key: &str,
    api_host: &str,
) -> AppResult<WeatherForDate> {
    let url = weather_daily_url(api_host, lat, lon);
    log::info!("天气查询: date={date_local} ({lat},{lon})");
    let resp: DailyForecastResponse = http_get_json(&url, api_key)?;

    // 在预报列表中匹配选中日期（forecastStartTime 是 UTC，转本地日期比较）
    let daily = resp.days.into_iter().find_map(|d| {
        let local_date = utc_to_local_date(&d.forecast_start_time)?;
        if local_date == date_local {
            Some(WeatherDaily {
                date: local_date,
                text_day: d.daytime.condition.text.clone(),
                text_night: d.nighttime.condition.text.clone(),
                icon_code: d.daytime.condition.code.clone(),
                temp_max: d.temperature_max.value,
                temp_min: d.temperature_min.value,
                wind_scale: d.daytime.wind.scale,
                humidity: (d.daytime.humidity * 100.0).round().clamp(0.0, 100.0),
                precip: d.daytime.precipitation.amount.value,
            })
        } else {
            None
        }
    });

    Ok(WeatherForDate {
        date: date_local.to_string(),
        location_name: location_name.to_string(),
        daily,
    })
}

/// 阻塞 HTTP GET 并解析 JSON（ureq）。
/// 认证：请求头 X-QW-Api-Key。gzip：ureq gzip feature 自动解压。
fn http_get_json<T: for<'de> Deserialize<'de>>(url: &str, api_key: &str) -> AppResult<T> {
    let resp = ureq::get(url)
        .set("X-QW-Api-Key", api_key)
        .timeout(std::time::Duration::from_secs(8))
        .call();
    match resp {
        Ok(r) => {
            let body: T = r.into_json()?;
            Ok(body)
        }
        Err(ureq::Error::Status(code, response)) => {
            let body = response.into_string().unwrap_or_default();
            log::warn!("天气 API HTTP {code} 响应体: {body}");
            let detail = if body.is_empty() {
                match code {
                    401 => "认证失败：API Key 无效或未传入".into(),
                    403 => "无访问权限：请检查订阅类型与 API Host".into(),
                    404 => "路径不存在：请检查 API Host".into(),
                    429 => "请求过于频繁".into(),
                    _ => format!("HTTP {code}"),
                }
            } else {
                body
            };
            Err(AppError::Network(detail))
        }
        Err(e) => Err(AppError::Network(e.to_string())),
    }
}

/// UTC ISO 时间 → 本地日期 yyyy-MM-dd
fn utc_to_local_date(utc_iso: &str) -> Option<String> {
    use chrono::TimeZone;
    // 解析 "2024-08-10T22:00Z"
    let parsed = chrono::DateTime::parse_from_rfc3339(utc_iso)
        .ok()
        .or_else(|| {
            chrono::NaiveDateTime::parse_from_str(utc_iso, "%Y-%m-%dT%H:%MZ")
                .ok()
                .and_then(|n| chrono::FixedOffset::east_opt(0)?.from_local_datetime(&n).single())
        })?;
    Some(parsed.with_timezone(&chrono::Local).format("%Y-%m-%d").to_string())
}

// ============ 和风新版每日预报响应结构 ============

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DailyForecastResponse {
    days: Vec<RawDay>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawDay {
    forecast_start_time: String,
    temperature_max: TempValue,
    temperature_min: TempValue,
    daytime: PartData,
    nighttime: PartData,
}

#[derive(Deserialize)]
struct TempValue {
    value: f64,
}

#[derive(Deserialize)]
struct PartData {
    condition: Condition,
    wind: Wind,
    humidity: f64,
    precipitation: Precip,
}

#[derive(Deserialize)]
struct Condition {
    text: String,
    code: String,
}

#[derive(Deserialize)]
struct Wind {
    scale: i64,
}

#[derive(Deserialize)]
struct Precip {
    amount: PrecipAmount,
}

#[derive(Deserialize)]
struct PrecipAmount {
    value: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    fn mem_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);")
            .unwrap();
        conn
    }

    #[test]
    fn test_url_format() {
        let url = weather_daily_url("abc.qweatherapi.com", 39.923, 116.413);
        assert_eq!(url, "https://abc.qweatherapi.com/weather/v1/daily/39.92/116.41");
    }

    #[test]
    fn test_url_default_host() {
        let url = weather_daily_url("", 39.92, 116.41);
        assert_eq!(url, "https://devapi.qweather.com/weather/v1/daily/39.92/116.41");
    }

    #[test]
    fn test_config_defaults() {
        let conn = mem_conn();
        let key_state = WeatherKeyState::default();
        let cfg = get_config(&conn, &key_state).unwrap();
        assert!(!cfg.enabled);
        assert!(cfg.lat.is_none());
        assert!(!cfg.api_key_set);
    }

    #[test]
    fn test_config_latlon_roundtrip() {
        let conn = mem_conn();
        let key_state = WeatherKeyState::default();
        let dto = UpdateWeatherConfig {
            enabled: Some(true),
            lat: Some(39.92),
            lon: Some(116.41),
            location_name: Some("北京".into()),
            ..Default::default()
        };
        let updated = update_config(&conn, &key_state, dto).unwrap();
        assert!(updated.enabled);
        assert_eq!(updated.lat, Some(39.92));
        assert_eq!(updated.lon, Some(116.41));

        let reread = get_config(&conn, &key_state).unwrap();
        assert_eq!(reread.lat, Some(39.92));
        assert_eq!(reread.lon, Some(116.41));
    }

    #[test]
    fn test_api_key_state() {
        let state = WeatherKeyState::default();
        assert!(get_api_key(&state).is_none());
        set_api_key(&state, "test123").unwrap();
        assert_eq!(get_api_key(&state).as_deref(), Some("test123"));
    }

    #[test]
    fn test_utc_to_local_date() {
        let d = utc_to_local_date("2024-08-10T22:00Z");
        assert!(d.is_some());
        // UTC 22:00 → 东八区次日 06:00
        let d = d.unwrap();
        assert!(d.starts_with("2024-08-1"));
    }

    #[test]
    fn test_daily_response_parse() {
        let json = r#"{
            "days": [{
                "forecastStartTime": "2024-08-10T22:00Z",
                "forecastEndTime": "2024-08-11T22:00Z",
                "temperatureMax": { "value": 29.94, "unit": "°C" },
                "temperatureMin": { "value": 20.93, "unit": "°C" },
                "daytime": {
                    "condition": { "text": "小雨", "code": "305" },
                    "wind": { "scale": 2 },
                    "humidity": 0.52,
                    "precipitation": { "amount": { "value": 0.75, "unit": "mm" } }
                },
                "nighttime": {
                    "condition": { "text": "晴", "code": "100" },
                    "wind": { "scale": 2 },
                    "humidity": 0.56,
                    "precipitation": { "amount": { "value": 0, "unit": "mm" } }
                }
            }]
        }"#;
        let resp: DailyForecastResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.days.len(), 1);
        assert_eq!(resp.days[0].daytime.condition.text, "小雨");
        assert_eq!(resp.days[0].temperature_max.value, 29.94);
        assert_eq!(resp.days[0].daytime.humidity, 0.52);
    }
}
