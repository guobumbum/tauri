<script setup lang="ts">
import type { Dayjs } from 'dayjs'
import type { EventInstance } from '@/types/event'
import { computed } from 'vue'
import { isToday as isDateToday, isSameDay, toLocal } from '@/utils/date'

const props = defineProps<{
  month: Dayjs
  events: EventInstance[]
  selected: Dayjs
}>()

const emit = defineEmits<{
  dayClick: [Dayjs]
  eventClick: [EventInstance]
}>()

const weekLabels = ['一', '二', '三', '四', '五', '六', '日']

const cells = computed<Dayjs[]>(() => {
  const first = props.month.startOf('month')
  const startDow = first.day() // 0=周日 … 6=周六
  const offset = startDow === 0 ? 6 : startDow - 1 // 周一为首
  const gridStart = first.subtract(offset, 'day')
  return Array.from({ length: 42 }, (_, i) => gridStart.add(i, 'day'))
})

function inMonth(d: Dayjs): boolean {
  return d.isSame(props.month, 'month')
}

function eventsOn(d: Dayjs): EventInstance[] {
  return props.events.filter((e) => {
    const s = toLocal(e.instanceStart)
    const en = e.instanceEnd ? toLocal(e.instanceEnd) : null
    return isSameDay(d, s)
      || (en && isSameDay(d, en))
      || (d.isAfter(s) && en && d.isBefore(en))
  }).slice(0, 3)
}
</script>

<template>
  <div class="flex h-full flex-col">
    <!-- 星期头 -->
    <div class="grid grid-cols-7 border-b border-border">
      <div
        v-for="(w, i) in weekLabels"
        :key="i"
        class="py-2 text-center text-xs font-medium text-text-muted"
      >
        {{ w }}
      </div>
    </div>

    <!-- 月格 -->
    <div class="grid flex-1 grid-cols-7 grid-rows-6">
      <button
        v-for="(d, i) in cells"
        :key="i"
        class="relative flex flex-col items-start border-b border-r border-border p-1 text-left transition hover:bg-bg-secondary"
        :class="{
          'bg-today-highlight/40': isDateToday(d),
          'opacity-40': !inMonth(d),
        }"
        @click="emit('dayClick', d)"
      >
        <span
          class="mb-0.5 flex h-5 w-5 items-center justify-center rounded-full text-xs"
          :class="{
            'bg-accent font-bold text-white': isDateToday(d),
            'font-medium text-text-primary': !isDateToday(d) && isSameDay(d, selected),
            'text-text-secondary': !isDateToday(d) && !isSameDay(d, selected),
          }"
        >
          {{ d.date() }}
        </span>

        <!-- 日程点 -->
        <div class="flex w-full flex-col gap-0.5 overflow-hidden">
          <span
            v-for="ev in eventsOn(d)"
            :key="ev.event.id + ev.instanceStart"
            class="truncate rounded px-1 text-[10px] leading-tight"
            :style="{ backgroundColor: `${ev.event.color}22`, color: ev.event.color }"
            @click.stop="emit('eventClick', ev)"
          >
            {{ ev.event.title }}
          </span>
        </div>
      </button>
    </div>
  </div>
</template>
