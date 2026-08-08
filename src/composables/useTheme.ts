import type { ThemeMode } from '@/types/settings'
/**
 * 主题切换组合式函数 —— 技术设计 5.5
 * 支持 浅色 / 深色 / 跟随系统，通过 [data-theme] 切换 CSS 变量。
 */
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { useSettingsStore } from '@/stores/settings'

type ResolvedTheme = 'light' | 'dark'

const mediaQuery
  = typeof window !== 'undefined' ? window.matchMedia('(prefers-color-scheme: dark)') : null

function resolve(mode: ThemeMode): ResolvedTheme {
  if (mode === 'system') {
    return mediaQuery?.matches ? 'dark' : 'light'
  }
  return mode
}

export function useTheme() {
  const settings = useSettingsStore()
  const systemTheme = ref<ResolvedTheme>(mediaQuery?.matches ? 'dark' : 'light')

  const resolvedTheme = computed<ResolvedTheme>(() => resolve(settings.settings.theme))

  function apply(mode: ThemeMode = settings.settings.theme) {
    const r = resolve(mode)
    document.documentElement.dataset.theme = r
  }

  function cycle(): ThemeMode {
    const order: ThemeMode[] = ['light', 'dark', 'system']
    const idx = order.indexOf(settings.settings.theme)
    const next = order[(idx + 1) % order.length]
    void settings.updateSetting('theme', next)
    return next
  }

  function onSystemChange(e: MediaQueryListEvent) {
    systemTheme.value = e.matches ? 'dark' : 'light'
    if (settings.settings.theme === 'system') {
      apply('system')
    }
  }

  // 监听设置变化自动应用
  watch(() => settings.settings.theme, () => apply())

  onMounted(() => {
    mediaQuery?.addEventListener('change', onSystemChange)
    apply()
  })

  onUnmounted(() => {
    mediaQuery?.removeEventListener('change', onSystemChange)
  })

  return { resolvedTheme, systemTheme, apply, cycle }
}
