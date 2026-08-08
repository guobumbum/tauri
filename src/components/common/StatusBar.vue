<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'
import { useReminders } from '@/composables/useReminders'
import { toLocal } from '@/utils/date'

const { fetchUpcoming } = useReminders()
const nextReminder = ref<{ title: string, time: string } | null>(null)

let timer: ReturnType<typeof setInterval> | null = null

async function refresh() {
  const list = await fetchUpcoming(1)
  if (list.length) {
    nextReminder.value = {
      title: list[0].eventTitle,
      time: toLocal(list[0].triggerAt).format('HH:mm'),
    }
  }
  else {
    nextReminder.value = null
  }
}

onMounted(() => {
  refresh()
  // 每 60 秒刷新一次下一个提醒
  timer = setInterval(refresh, 60_000)
})

onUnmounted(() => {
  if (timer)
    clearInterval(timer)
})
</script>

<template>
  <footer class="flex h-7 shrink-0 items-center justify-between border-t border-border bg-bg-secondary px-4 text-xs text-text-muted">
    <span class="flex items-center gap-1.5">
      <span class="inline-block h-1.5 w-1.5 rounded-full bg-accent" />
      托盘常驻
    </span>
    <span v-if="nextReminder">
      下一个提醒：{{ nextReminder.time }} {{ nextReminder.title }}
    </span>
    <span v-else>暂无待触发提醒</span>
  </footer>
</template>
