<script setup lang="ts">
import type { EventInstance } from '@/types/event'
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import TimeGrid from '@/components/calendar/TimeGrid.vue'
import ViewNav from '@/components/common/ViewNav.vue'
import { useEvents } from '@/composables/useEvents'
import { useEventsStore } from '@/stores/events'
import { useTagsStore } from '@/stores/tags'
import { useUiStore } from '@/stores/ui'
import { dayjs, eachDay, endOfWeek, now, startOfWeek, toUtcIso } from '@/utils/date'

const route = useRoute()
const router = useRouter()
const store = useEventsStore()
const ui = useUiStore()
const tags = useTagsStore()
const { updateByDrag } = useEvents()

const date = computed(() => {
  const d = route.params.date
  return typeof d === 'string' && d ? dayjs(d) : dayjs()
})

const weekStart = computed(() => startOfWeek(date.value, 1))
const weekEnd = computed(() => endOfWeek(date.value, 1))

const range = computed(() => {
  return `${weekStart.value.format('M月D日')} — ${weekEnd.value.format('M月D日')}`
})

const days = computed(() => eachDay(weekStart.value, weekEnd.value))

function navigate(delta: number) {
  router.push(`/week/${date.value.add(delta * 7, 'day').format('YYYY-MM-DD')}`)
}

function goToday() {
  router.push('/week')
}

function onEventClick(ev: EventInstance) {
  ui.openEventEditor(ev)
}

/** 拖拽移动：更新开始时间（保持时长） */
async function onEventMove(instance: EventInstance, newStartIso: string) {
  if (instance.instanceEnd) {
    const duration = new Date(instance.instanceEnd).getTime() - new Date(instance.instanceStart).getTime()
    const newEndIso = new Date(new Date(newStartIso).getTime() + duration).toISOString()
    await updateByDrag(instance.event.id, { startTime: newStartIso, endTime: newEndIso })
  }
  else {
    await updateByDrag(instance.event.id, { startTime: newStartIso })
  }
}

/** 拉伸：更新结束时间 */
async function onEventResize(instance: EventInstance, newEndIso: string) {
  await updateByDrag(instance.event.id, { endTime: newEndIso })
}

async function load() {
  const start = weekStart.value.startOf('day')
  const end = weekEnd.value.endOf('day')
  await store.fetchEvents(toUtcIso(start), toUtcIso(end), tags.activeTagId)
}

onMounted(load)
watch(date, load)
watch(() => tags.activeTagId, load)

const scrollRef = ref<HTMLElement | null>(null)
onMounted(() => {
  setTimeout(() => {
    const h = now().hour()
    if (scrollRef.value)
      scrollRef.value.scrollTop = Math.max(0, (h - 2) * 56)
  }, 100)
})
</script>

<template>
  <section class="flex h-full flex-col p-4">
    <ViewNav
      :title="date.isSame(dayjs(), 'week') ? '本周' : '周视图'"
      :subtitle="range"
      :date="date"
      @prev="navigate(-1)"
      @next="navigate(1)"
      @today="goToday"
      @create="ui.openQuickCreate()"
    />

    <div ref="scrollRef" class="flex-1 overflow-y-auto">
      <TimeGrid
        :days="days"
        :events="store.events"
        @event-click="onEventClick"
        @event-move="onEventMove"
        @event-resize="onEventResize"
      />
    </div>
  </section>
</template>
