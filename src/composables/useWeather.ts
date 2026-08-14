/**
 * 天气 composable —— 可选增强功能（v1.0 MVP 之外）
 * 新版和风 API 直接用经纬度，无需 GeoAPI 城市搜索。
 */
import type {
  UpdateWeatherConfig,
  WeatherConfig,
  WeatherForDate,
} from '@/types/weather'
import { invoke, isTauri } from '@/composables/useTauri'

/** 读取天气配置 */
export function fetchWeatherConfig(): Promise<WeatherConfig> {
  if (!isTauri()) {
    return Promise.resolve({
      enabled: false,
      lat: null,
      lon: null,
      locationName: '',
      apiHost: '',
      apiKeySet: false,
    })
  }
  return invoke<WeatherConfig>('get_weather_config')
}

/** 更新天气配置（部分字段） */
export function updateWeatherConfig(payload: UpdateWeatherConfig): Promise<WeatherConfig> {
  return invoke<WeatherConfig>('update_weather_config', { payload })
}

/** 设置天气 API Key（存环境变量 + 进程内状态） */
export function setWeatherApiKey(key: string): Promise<void> {
  return invoke<void>('set_weather_api_key', { key })
}

/** 获取某日天气（关联日历选中日期，date 格式 yyyy-MM-dd） */
export function getWeather(date: string): Promise<WeatherForDate> {
  return invoke<WeatherForDate>('get_weather', { date })
}
