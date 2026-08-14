//! 天气命令 —— 可选增强（v1.0 MVP 之外）
//! 新版和风 API 直接用经纬度查询，无需 GeoAPI 城市搜索。
use tauri::State;

use super::lock_conn;
use crate::db::DbState;
use crate::errors::{AppError, AppResult};
use crate::models::weather::{UpdateWeatherConfig, WeatherConfig, WeatherForDate};
use crate::services::weather_service::{self, WeatherKeyState};

/// 读取天气配置（含 apiKeySet 状态）
#[tauri::command]
pub async fn get_weather_config(
    state: State<'_, DbState>,
    key_state: State<'_, WeatherKeyState>,
) -> AppResult<WeatherConfig> {
    let conn = lock_conn(&state)?;
    weather_service::get_config(&conn, &key_state)
}

/// 更新天气配置
#[tauri::command]
pub async fn update_weather_config(
    payload: UpdateWeatherConfig,
    state: State<'_, DbState>,
    key_state: State<'_, WeatherKeyState>,
) -> AppResult<WeatherConfig> {
    let conn = lock_conn(&state)?;
    weather_service::update_config(&conn, &key_state, payload)
}

/// 设置天气 API Key（存环境变量 + 进程内状态）
#[tauri::command]
pub async fn set_weather_api_key(
    key: String,
    key_state: State<'_, WeatherKeyState>,
) -> AppResult<()> {
    weather_service::set_api_key(&key_state, &key)
}

/// 获取某日天气（关联日历选中日期，date 格式 yyyy-MM-dd）
#[tauri::command]
pub async fn get_weather(
    date: String,
    state: State<'_, DbState>,
    key_state: State<'_, WeatherKeyState>,
) -> AppResult<WeatherForDate> {
    let api_key = weather_service::get_api_key(&key_state)
        .ok_or_else(|| AppError::Config("未配置天气 API Key".into()))?;

    let cfg = {
        let conn = lock_conn(&state)?;
        weather_service::get_config(&conn, &key_state)
    }?;

    let lat = cfg.lat.ok_or_else(|| AppError::Config("未设置位置".into()))?;
    let lon = cfg.lon.ok_or_else(|| AppError::Config("未设置位置".into()))?;
    let api_host = cfg.api_host.clone();
    let location_name = cfg.location_name.clone();
    let date_for_task = date.clone();

    tokio::task::spawn_blocking(move || {
        weather_service::fetch_weather(&date_for_task, lat, lon, &location_name, &api_key, &api_host)
    })
    .await
    .map_err(|e| AppError::Network(format!("天气查询任务失败: {e}")))?
}
