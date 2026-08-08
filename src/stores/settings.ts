/**
 * 设置 Store —— 唯一设置来源
 * 优先用本地缓存快速可用，Tauri 环境下与后端 settings 表同步。
 */
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke, isTauri } from '@/composables/useTauri'
import {
  type AppSettings,
  DEFAULT_SETTINGS,
  type ThemeMode,
  type TimeFormat,
  type WeekStart,
} from '@/types/settings'

const STORAGE_KEY = 'richeng:settings'

function loadFromStorage(): AppSettings {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (raw) {
      return { ...DEFAULT_SETTINGS, ...(JSON.parse(raw) as Partial<AppSettings>) }
    }
  }
  catch {
    // 损坏数据回退默认
  }
  return { ...DEFAULT_SETTINGS }
}

export const useSettingsStore = defineStore('settings', () => {
  const settings = ref<AppSettings>({ ...DEFAULT_SETTINGS })
  const loaded = ref(false)

  async function init() {
    // 本地缓存优先，确保断网/后端未就绪也能用
    settings.value = loadFromStorage()
    loaded.value = true

    if (isTauri()) {
      try {
        const remote = await invoke<Partial<AppSettings>>('get_settings')
        settings.value = { ...DEFAULT_SETTINGS, ...remote }
      }
      catch {
        // 后端未就绪时静默回退本地（M1 骨架阶段容错）
      }
    }
  }

  async function updateTheme(theme: ThemeMode) {
    return updateSetting('theme', theme)
  }

  async function updateWeekStart(weekStart: WeekStart) {
    return updateSetting('weekStart', weekStart)
  }

  async function updateTimeFormat(timeFormat: TimeFormat) {
    return updateSetting('timeFormat', timeFormat)
  }

  async function updateSetting<K extends keyof AppSettings>(
    key: K,
    value: AppSettings[K],
  ) {
    settings.value = { ...settings.value, [key]: value }
    persist()
    if (isTauri()) {
      try {
        await invoke('update_setting', { key, value })
      }
      catch {
        // 后端不可用时仅本地保存
      }
    }
  }

  function persist() {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(settings.value))
  }

  return {
    settings,
    loaded,
    init,
    updateSetting,
    updateTheme,
    updateWeekStart,
    updateTimeFormat,
  }
})
