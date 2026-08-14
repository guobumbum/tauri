//! 天气数据模型 —— 可选增强功能（v1.0 MVP 之外）
//! 违反 MVP「零外联」红线，故设计为：用户显式配置 API Key 后才启用，断网优雅降级。
//! API：和风天气 QWeather 新版 API（/weather/v1/daily/{lat}/{lon}）
//! 注意：API Key 不在此结构体中传输，由后端从环境变量读取，仅向前端返回 apiKeySet 布尔。
use serde::{Deserialize, Serialize};

/// 天气配置（持久化于 settings KV 表，weather* 前缀）
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WeatherConfig {
    /// 是否启用天气功能
    pub enabled: bool,
    /// 纬度（十进制，如 39.92）
    pub lat: Option<f64>,
    /// 经度（十进制，如 116.41）
    pub lon: Option<f64>,
    /// 位置显示名（如 "北京" / "自动定位"）
    pub location_name: String,
    /// API Host（留空用默认；新版 API 需填控制台专属 Host）
    pub api_host: String,
    /// API Key 是否已配置（只读状态，不回传真实 key）
    pub api_key_set: bool,
}

/// 前端提交的配置更新（不含 api_key）
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWeatherConfig {
    pub enabled: Option<bool>,
    pub lat: Option<f64>,
    pub lon: Option<f64>,
    pub location_name: Option<String>,
    pub api_host: Option<String>,
}

/// 某日天气（用于返回前端展示）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherDaily {
    /// 日期 yyyy-MM-dd（本地）
    pub date: String,
    /// 白天天气文字（如 "晴"）
    pub text_day: String,
    /// 夜间天气文字
    pub text_night: String,
    /// 和风图标代码（白天）
    pub icon_code: String,
    /// 最高温（摄氏）
    pub temp_max: f64,
    /// 最低温（摄氏）
    pub temp_min: f64,
    /// 白天风力等级
    pub wind_scale: i64,
    /// 湿度（百分比 0-100）
    pub humidity: f64,
    /// 降水量(mm)
    pub precip: f64,
}

/// 天气查询返回（关联日历选中日期）
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WeatherForDate {
    /// 选中的本地日期 yyyy-MM-dd
    pub date: String,
    pub location_name: String,
    /// 该日预报（超预报范围则为 None）
    pub daily: Option<WeatherDaily>,
}
