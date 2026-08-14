/**
 * 天气类型 —— 对应后端 models/weather.rs（camelCase 序列化一致）
 * 可选增强功能（v1.0 MVP 之外），违反「零外联」红线，故设计为用户显式启用、断网降级。
 * 新版和风 API 直接用经纬度查询，无需 GeoAPI。
 */

/** 天气配置 */
export interface WeatherConfig {
  enabled: boolean
  /** 纬度 */
  lat: number | null
  /** 经度 */
  lon: number | null
  /** 位置显示名 */
  locationName: string
  /** API Host（留空用默认；新版 API 需填控制台专属 Host） */
  apiHost: string
  /** API Key 是否已配置（只读，不回传真实 key） */
  apiKeySet: boolean
}

/** 配置更新 DTO（字段全部可选） */
export interface UpdateWeatherConfig {
  enabled?: boolean
  lat?: number
  lon?: number
  locationName?: string
  apiHost?: string
}

/** 某日预报 */
export interface WeatherDaily {
  date: string
  textDay: string
  textNight: string
  iconCode: string
  tempMax: number
  tempMin: number
  windScale: number
  humidity: number
  precip: number
}

/** 关联日历日期的天气返回 */
export interface WeatherForDate {
  date: string
  locationName: string
  daily: WeatherDaily | null
}
