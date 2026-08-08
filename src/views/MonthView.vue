<script setup lang="ts">
import type { EventInstance } from '@/types/event'
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import MonthGrid from '@/components/calendar/MonthGrid.vue'
import ViewNav from '@/components/common/ViewNav.vue'
import { useEventsStore } from '@/stores/events'
import { useTagsStore } from '@/stores/tags'
import { useUiStore } from '@/stores/ui'
import { dayjs, now, toUtcIso } from '@/utils/date'

const route = useRoute()
const router = useRouter()
const store = useEventsStore()
const ui = useUiStore()
const tags = useTagsStore()

const date = computed(() => {
  const d = route.params.date
  return typeof d === 'string' && d ? dayjs(d) : dayjs()
})

const month = computed(() => date.value.startOf('month'))
const selected = ref(date.value)

const label = computed(() => date.value.format('YYYY年 M月'))

function navigate(delta: number) {
  router.push(`/month/${date.value.add(delta, 'month').format('YYYY-MM-DD')}`)
}

function goToday() {
  router.push('/month')
}

function onDayClick(d: import('dayjs').Dayjs) {
  selected.value = d
  // 双击或直接跳日视图，这里点击日格进入该日视图
  router.push(`/day/${d.format('YYYY-MM-DD')}`)
}

function onEventClick(ev: EventInstance) {
  ui.openEventEditor(ev)
}

async function load() {
  const start = month.value.startOf('month').subtract(7, 'day')
  const end = month.value.endOf('month').add(7, 'day')
  await store.fetchEvents(toUtcIso(start), toUtcIso(end), tags.activeTagId)
}

onMounted(load)
watch(date, load)
watch(() => tags.activeTagId, load)

// 避免未使用警告
void now
</script>

<template>
  <section class="flex h-full flex-col p-4">
    <ViewNav
      :title="date.isSame(dayjs(), 'month') ? '本月' : '月视图'"
      :subtitle="label"
      :date="date"
      @prev="navigate(-1)"
      @next="navigate(1)"
      @today="goToday"
      @create="ui.openQuickCreate()"
    />

    <div class="flex-1 overflow-hidden">
      <MonthGrid
        :month="month"
        :events="store.events"
        :selected="selected"
        @day-click="onDayClick"
        @event-click="onEventClick"
      />
    </div>
  </section>
</template>
