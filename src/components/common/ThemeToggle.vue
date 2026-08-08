<script setup lang="ts">
import type { ThemeMode } from '@/types/settings'
import { computed } from 'vue'
import { useTheme } from '@/composables/useTheme'
import { useSettingsStore } from '@/stores/settings'

const { cycle } = useTheme()
const settings = useSettingsStore()

const label = computed(() => {
  const map: Record<ThemeMode, string> = {
    light: '浅色',
    dark: '深色',
    system: '跟随系统',
  }
  return map[settings.settings.theme]
})
</script>

<template>
  <button
    class="rounded-md px-2 py-1.5 text-sm text-text-secondary transition hover:bg-bg-tertiary hover:text-text-primary"
    :title="`当前：${label}（点击切换）`"
    @click="cycle()"
  >
    {{ label }}
  </button>
</template>
