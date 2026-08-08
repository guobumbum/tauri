<script setup lang="ts">
import { computed, onUnmounted, ref } from 'vue'
import { HOUR_HEIGHT } from '@/utils/constants'

const props = defineProps<{
  /** 列所在日的本地起始 00:00 */
  dayStart: import('dayjs').Dayjs
}>()

const now = ref(new Date())

// 每分钟更新一次位置
const timer = setInterval(() => {
  now.value = new Date()
}, 60_000)
onUnmounted(() => clearInterval(timer))

/** 是否在当天范围内（避免非今日列也画线） */
const visible = computed(() => {
  const today = new Date()
  return props.dayStart.format('YYYY-MM-DD')
    === `${today.getFullYear()}-${String(today.getMonth() + 1).padStart(2, '0')}-${String(today.getDate()).padStart(2, '0')}`
})

const top = computed(() => {
  const d = new Date()
  const minutes = d.getHours() * 60 + d.getMinutes()
  return (minutes / 60) * HOUR_HEIGHT
})
</script>

<template>
  <div
    v-if="visible"
    class="pointer-events-none absolute left-0 right-0 z-20 flex items-center"
    :style="{ top: `${top}px` }"
  >
    <span class="-ml-1 h-2 w-2 rounded-full bg-time-indicator" />
    <span class="h-0.5 flex-1 bg-time-indicator" />
  </div>
</template>
