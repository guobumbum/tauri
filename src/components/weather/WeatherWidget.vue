<script setup lang="ts">
import type { WeatherConfig, WeatherForDate } from '@/types/weather'
import { computed, onMounted, ref, watch } from 'vue'
/**
 * 天气组件（可选增强）—— 放置在侧栏左下角
 * 新版和风 API 直接用经纬度查询每日预报，无需 GeoAPI。
 * 与日历关联：监听 ui.currentDate 变化自动刷新该日天气。
 * 三态：① 未配 API Key → 输入  ② 未定位 → 一键定位  ③ 已配置 → 展示
 */
import {
  fetchWeatherConfig,
  getWeather,
  setWeatherApiKey,
  updateWeatherConfig,
} from '@/composables/useWeather'
import { useUiStore } from '@/stores/ui'
import { dayjs } from '@/utils/date'

const ui = useUiStore()

const config = ref<WeatherConfig | null>(null)
const weather = ref<WeatherForDate | null>(null)
const loading = ref(false)
const errorMsg = ref('')
const searchError = ref('')
const showSettings = ref(false)
const expanded = ref(true)

// API Key 输入
const apiKeyInput = ref('')
const savingKey = ref(false)
// 定位中
const locating = ref(false)

function toMsg(e: unknown, fallback: string): string {
  if (typeof e === 'string')
    return e
  if (e instanceof Error)
    return e.message
  return fallback
}

function iconEmoji(code: string): string {
  const n = Number.parseInt(code, 10)
  if (Number.isNaN(n))
    return '🌤️'
  if (n === 100)
    return '☀️'
  if ([101, 102, 103].includes(n))
    return '⛅'
  if (n === 104)
    return '☁️'
  if (n === 150)
    return '🌙'
  if ([151, 152, 153].includes(n))
    return '☁️'
  if ([300, 301, 302, 303, 304].includes(n))
    return '⛈️'
  if (n === 305)
    return '🌦️'
  if ([306, 307, 308, 309].includes(n))
    return '🌧️'
  if (n >= 310 && n <= 318)
    return '🌧️'
  if (n >= 400 && n <= 410)
    return '❄️'
  if (n >= 500 && n <= 515)
    return '🌫️'
  return '🌤️'
}

const hasKey = computed(() => config.value?.apiKeySet ?? false)
const hasLocation = computed(() => config.value?.lat != null && config.value?.lon != null)
const isEnabled = computed(() => config.value?.enabled ?? false)
const selectedDateLabel = computed(() => {
  const d = ui.currentDate
  const today = dayjs().format('YYYY-MM-DD')
  return d.format('YYYY-MM-DD') === today ? '今天' : d.format('M月D日')
})

async function loadConfig() {
  try {
    config.value = await fetchWeatherConfig()
  }
  catch {
    config.value = null
  }
}

async function loadWeather() {
  if (!config.value || !config.value.enabled || !config.value.apiKeySet || config.value.lat == null || config.value.lon == null) {
    weather.value = null
    return
  }
  loading.value = true
  errorMsg.value = ''
  try {
    weather.value = await getWeather(ui.currentDate.format('YYYY-MM-DD'))
  }
  catch (e) {
    weather.value = null
    errorMsg.value = toMsg(e, '天气获取失败')
  }
  finally {
    loading.value = false
  }
}

async function saveKey() {
  const key = apiKeyInput.value.trim()
  if (!key)
    return
  savingKey.value = true
  try {
    await setWeatherApiKey(key)
    apiKeyInput.value = ''
    await loadConfig()
    await loadWeather()
  }
  catch (e) {
    errorMsg.value = toMsg(e, '保存 Key 失败')
  }
  finally {
    savingKey.value = false
  }
}

function getPosition(): Promise<GeolocationPosition> {
  return new Promise((resolve, reject) => {
    if (!('geolocation' in navigator)) {
      reject(new Error('当前环境不支持定位'))
      return
    }
    navigator.geolocation.getCurrentPosition(resolve, reject, {
      enableHighAccuracy: false,
      timeout: 10_000,
      maximumAge: 600_000,
    })
  })
}

async function autoLocate() {
  locating.value = true
  searchError.value = ''
  try {
    const pos = await getPosition()
    config.value = await updateWeatherConfig({
      lat: pos.coords.latitude,
      lon: pos.coords.longitude,
      locationName: '当前位置',
      enabled: true,
    })
    await loadWeather()
  }
  catch (e) {
    const err = e as GeolocationPositionError
    if (err?.code === 1)
      searchError.value = '定位授权被拒绝（请在系统设置允许）'
    else if (err?.code === 3)
      searchError.value = '定位超时'
    else
      searchError.value = toMsg(e, '定位失败')
  }
  finally {
    locating.value = false
  }
}

async function onApiHostChange(host: string) {
  try {
    config.value = await updateWeatherConfig({ apiHost: host.trim() })
  }
  catch (e) {
    errorMsg.value = toMsg(e, '保存 API Host 失败')
  }
}

async function toggleEnabled() {
  if (!config.value)
    return
  try {
    config.value = await updateWeatherConfig({ enabled: !config.value.enabled })
    await loadWeather()
  }
  catch (e) {
    errorMsg.value = toMsg(e, '切换失败')
  }
}

watch(() => ui.currentDate, () => {
  if (config.value?.enabled && config.value.apiKeySet && config.value.lat != null)
    loadWeather()
})

onMounted(async () => {
  await loadConfig()
  await loadWeather()
})
</script>

<template>
  <div class="weather-widget border-t border-border bg-bg-secondary">
    <!-- 标题栏 -->
    <div class="flex items-center justify-between px-3 py-2">
      <button
        class="flex items-center gap-1.5 text-xs font-medium text-text-secondary transition hover:text-text-primary"
        @click="expanded = !expanded"
      >
        <span>{{ expanded ? '▾' : '▸' }}</span>
        <span>🌤️ 天气</span>
      </button>
      <div class="flex items-center gap-1">
        <button
          v-if="hasKey"
          class="text-text-muted transition hover:text-text-primary"
          :title="isEnabled ? '关闭天气' : '开启天气'"
          @click="toggleEnabled"
        >
          <span :class="isEnabled ? 'text-accent' : ''">●</span>
        </button>
        <button
          class="text-text-muted transition hover:text-text-primary"
          title="设置"
          @click="showSettings = !showSettings"
        >
          ⚙
        </button>
      </div>
    </div>

    <div v-show="expanded" class="px-3 pb-3">
      <!-- 设置面板 -->
      <template v-if="showSettings">
        <!-- API Key -->
        <div class="mb-2">
          <p class="mb-1 text-xs text-text-muted">
            和风天气 API Key
            <span v-if="hasKey" class="text-success">（已配置）</span>
          </p>
          <div class="flex gap-1">
            <input
              v-model="apiKeyInput"
              type="password"
              placeholder="粘贴 API Key"
              class="flex-1 rounded border border-border bg-bg-tertiary px-2 py-1 text-xs outline-none focus:border-accent"
              @keydown.enter="saveKey"
            >
            <button
              class="rounded bg-accent px-2 py-1 text-xs text-white transition hover:bg-accent-hover disabled:opacity-50"
              :disabled="savingKey"
              @click="saveKey"
            >
              保存
            </button>
          </div>
          <p class="mt-1 text-[10px] leading-tight text-text-muted">
            存于环境变量 RICHENG_WEATHER_API_KEY。
            <a href="https://dev.qweather.com/" target="_blank" class="text-accent underline">获取 →</a>
          </p>
        </div>

        <!-- API Host -->
        <div v-if="hasKey" class="mb-2">
          <p class="mb-1 text-xs text-text-muted">
            API Host
          </p>
          <input
            :value="config?.apiHost || ''"
            type="text"
            placeholder="留空用默认，如 abc123.qweatherapi.com"
            class="w-full rounded border border-border bg-bg-tertiary px-2 py-1 text-xs outline-none focus:border-accent"
            @change="onApiHostChange(($event.target as HTMLInputElement).value)"
          >
        </div>

        <!-- 位置 -->
        <div v-if="hasKey" class="mb-2">
          <p class="mb-1 text-xs text-text-muted">
            位置
          </p>
          <div v-if="hasLocation" class="flex items-center justify-between rounded border border-border bg-bg-tertiary px-2 py-1">
            <span class="text-xs">📍 {{ config?.locationName }}</span>
            <span class="text-[10px] text-text-muted">{{ config?.lat?.toFixed(2) }}, {{ config?.lon?.toFixed(2) }}</span>
          </div>
          <button
            class="w-full rounded border border-border bg-bg-tertiary px-2 py-1.5 text-xs text-accent transition hover:bg-bg-primary disabled:opacity-50"
            :disabled="locating"
            @click="autoLocate"
          >
            {{ locating ? '定位中…' : hasLocation ? '重新定位' : '📍 检测当前位置' }}
          </button>
          <p v-if="searchError" class="mt-1 text-[10px] leading-tight text-danger">
            {{ searchError }}
          </p>
        </div>

        <button
          class="mt-1 text-[10px] text-text-muted hover:text-text-primary"
          @click="showSettings = false"
        >
          完成
        </button>
      </template>

      <!-- 展示态 -->
      <template v-else>
        <!-- 引导：未配 Key -->
        <div v-if="!hasKey" class="py-1 text-center">
          <p class="text-xs text-text-secondary">
            接入天气预报
          </p>
          <p class="mt-0.5 text-[10px] text-text-muted">
            可选功能，需配置 API Key
          </p>
          <button
            class="mt-1.5 rounded bg-accent px-2.5 py-1 text-xs text-white transition hover:bg-accent-hover"
            @click="showSettings = true"
          >
            配置
          </button>
        </div>

        <!-- 引导：未定位 -->
        <div v-else-if="!hasLocation" class="py-1 text-center">
          <p class="text-xs text-text-secondary">
            需要获取你的位置
          </p>
          <button
            class="mt-1.5 rounded bg-accent px-2.5 py-1 text-xs text-white transition hover:bg-accent-hover"
            @click="autoLocate"
          >
            📍 一键定位
          </button>
        </div>

        <!-- 未启用 -->
        <div v-else-if="!isEnabled" class="py-1 text-center">
          <p class="text-xs text-text-muted">
            天气已关闭
          </p>
          <button class="mt-1 text-[10px] text-accent hover:underline" @click="toggleEnabled">
            开启
          </button>
        </div>

        <!-- 加载中 -->
        <div v-else-if="loading" class="py-2 text-center text-xs text-text-muted">
          加载中…
        </div>

        <!-- 错误 -->
        <div v-else-if="errorMsg" class="py-1 text-center">
          <p class="text-xs text-text-muted">
            天气暂不可用
          </p>
          <p class="mt-0.5 text-[10px] text-text-muted">
            {{ errorMsg }}
          </p>
          <button class="mt-1 text-[10px] text-accent hover:underline" @click="loadWeather">
            重试
          </button>
        </div>

        <!-- 天气数据 -->
        <div v-else-if="weather?.daily" class="py-1">
          <div class="flex items-center gap-2">
            <span class="text-2xl">{{ iconEmoji(weather.daily.iconCode) }}</span>
            <div>
              <p class="text-lg font-semibold leading-none">
                {{ weather.daily.tempMax }}°/{{ weather.daily.tempMin }}°
              </p>
              <p class="mt-0.5 text-xs text-text-secondary">
                {{ weather.daily.textDay }}
              </p>
            </div>
          </div>
          <div class="mt-1.5 flex items-center justify-between text-[10px] text-text-muted">
            <span>📍 {{ weather.locationName }}</span>
            <span>{{ selectedDateLabel }}</span>
          </div>
          <div class="mt-1 flex items-center gap-3 text-[10px] text-text-muted">
            <span>💨 {{ weather.daily.windScale }}级</span>
            <span>💧 {{ weather.daily.humidity }}%</span>
          </div>
        </div>

        <!-- 无数据 -->
        <div v-else class="py-2 text-center text-[10px] text-text-muted">
          该日暂无预报（仅支持未来 7 天）
        </div>
      </template>
    </div>
  </div>
</template>
