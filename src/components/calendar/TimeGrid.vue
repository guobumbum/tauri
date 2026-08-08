<script setup lang="ts">
import type { Dayjs } from 'dayjs'
import type { EventInstance } from '@/types/event'
import { computed, onUnmounted, ref } from 'vue'
import { HOUR_HEIGHT, HOURS_PER_DAY } from '@/utils/constants'
import { isToday as isDateToday, toLocal } from '@/utils/date'
import CurrentTimeLine from './CurrentTimeLine.vue'
import EventBlock from './EventBlock.vue'

const props = defineProps<{
  /** 网格列对应的日期（日视图=1天，周视图=7天） */
  days: Dayjs[]
  /** 范围内的日程实例 */
  events: EventInstance[]
}>()

const emit = defineEmits<{
  eventClick: [EventInstance]
  /** 拖拽移动结束：新开始时间 ISO UTC */
  eventMove: [instance: EventInstance, newStartIso: string]
  /** 拉伸结束：新结束时间 ISO UTC */
  eventResize: [instance: EventInstance, newEndIso: string]
}>()

const hours = computed(() => Array.from({ length: HOURS_PER_DAY }, (_, i) => i))
const totalHeight = computed(() => HOURS_PER_DAY * HOUR_HEIGHT)

/** 按列分组的日程 */
const eventsByDay = computed(() => {
  return props.days.map((day) => {
    const dayStart = day.startOf('day')
    const dayEnd = day.endOf('day')
    return props.events.filter((e) => {
      const es = new Date(e.instanceStart).getTime()
      const ee = e.instanceEnd ? new Date(e.instanceEnd).getTime() : es
      return es < dayEnd.valueOf() && ee > dayStart.valueOf()
    })
  })
})

const weekLabels = ['一', '二', '三', '四', '五', '六', '日']
function dowLabel(day: Dayjs): string {
  return weekLabels[(day.day() + 6) % 7]
}

// ===== 拖拽逻辑 =====
interface DragState {
  type: 'move' | 'resize'
  instance: EventInstance
  dayIndex: number
  startY: number
  /** 原始开始时间相对列起点的分钟偏移 */
  origStartMin: number
  /** 原始时长分钟 */
  origDurationMin: number
}

const dragState = ref<DragState | null>(null)
/** 拖拽预览 { instanceKey, top, height } */
const preview = ref<{ key: string, top: number, height: number } | null>(null)

/** 15 分钟吸附 */
const SNAP_MIN = 15
function snap(min: number): number {
  return Math.round(min / SNAP_MIN) * SNAP_MIN
}

/** 列 DOM 引用 */
const columnRefs = ref<(HTMLElement | null)[]>([])
function setColumnRef(el: unknown, idx: number) {
  columnRefs.value[idx] = el as HTMLElement | null
}

function calcMinutes(clientY: number, dayIndex: number): number {
  const col = columnRefs.value[dayIndex]
  if (!col)
    return 0
  const rect = col.getBoundingClientRect()
  const y = clientY - rect.top
  return (y / HOUR_HEIGHT) * 60
}

function onStartMove(instance: EventInstance, e: MouseEvent) {
  const dayIndex = findDayIndex(instance)
  if (dayIndex < 0)
    return
  const startMin = calcStartMin(instance, dayIndex)
  const durationMin = calcDurationMin(instance)
  dragState.value = {
    type: 'move',
    instance,
    dayIndex,
    startY: e.clientY,
    origStartMin: startMin,
    origDurationMin: durationMin,
  }
  document.addEventListener('mousemove', onMouseMove)
  document.addEventListener('mouseup', onMouseUp)
}

function onStartResize(instance: EventInstance, e: MouseEvent) {
  const dayIndex = findDayIndex(instance)
  if (dayIndex < 0)
    return
  const startMin = calcStartMin(instance, dayIndex)
  const durationMin = calcDurationMin(instance)
  dragState.value = {
    type: 'resize',
    instance,
    dayIndex,
    startY: e.clientY,
    origStartMin: startMin,
    origDurationMin: durationMin,
  }
  document.addEventListener('mousemove', onMouseMove)
  document.addEventListener('mouseup', onMouseUp)
}

function findDayIndex(instance: EventInstance): number {
  const start = toLocal(instance.instanceStart)
  return props.days.findIndex(d => d.isSame(start, 'day'))
}

function calcStartMin(instance: EventInstance, dayIndex: number): number {
  const dayStart = props.days[dayIndex].startOf('day')
  return toLocal(instance.instanceStart).diff(dayStart, 'minute')
}

function calcDurationMin(instance: EventInstance): number {
  if (!instance.instanceEnd)
    return 60
  const s = toLocal(instance.instanceStart)
  const e = toLocal(instance.instanceEnd)
  return e.diff(s, 'minute')
}

function onMouseMove(e: MouseEvent) {
  if (!dragState.value)
    return
  const { type, instance, dayIndex, origStartMin, origDurationMin } = dragState.value
  const currentMin = calcMinutes(e.clientY, dayIndex)

  if (type === 'move') {
    // 新开始 = 原始 + 鼠标偏移
    const deltaMin = currentMin - calcMinutes(dragState.value.startY, dayIndex)
    let newStartMin = snap(origStartMin + deltaMin)
    newStartMin = Math.max(0, Math.min(24 * 60 - origDurationMin, newStartMin))
    preview.value = {
      key: instance.event.id + instance.instanceStart,
      top: (newStartMin / 60) * HOUR_HEIGHT,
      height: (origDurationMin / 60) * HOUR_HEIGHT - 2,
    }
  }
  else {
    // resize：新时长 = 原始 + 鼠标偏移
    const deltaMin = currentMin - calcMinutes(dragState.value.startY, dayIndex)
    let newDurationMin = snap(origDurationMin + deltaMin)
    newDurationMin = Math.max(15, Math.min(24 * 60 - origStartMin, newDurationMin))
    preview.value = {
      key: instance.event.id + instance.instanceStart,
      top: (origStartMin / 60) * HOUR_HEIGHT,
      height: (newDurationMin / 60) * HOUR_HEIGHT - 2,
    }
  }
}

function onMouseUp() {
  if (dragState.value && preview.value) {
    const { type, instance, dayIndex, origStartMin } = dragState.value
    const dayStart = props.days[dayIndex].startOf('day')

    if (type === 'move') {
      const newStartMin = (preview.value.top / HOUR_HEIGHT) * 60
      const newStart = dayStart.add(newStartMin, 'minute')
      emit('eventMove', instance, newStart.utc().toISOString())
    }
    else {
      const newDurationMin = (preview.value.height + 2) / HOUR_HEIGHT * 60
      const newEnd = dayStart.add(origStartMin + newDurationMin, 'minute')
      emit('eventResize', instance, newEnd.utc().toISOString())
    }
  }
  dragState.value = null
  preview.value = null
  document.removeEventListener('mousemove', onMouseMove)
  document.removeEventListener('mouseup', onMouseUp)
}

onUnmounted(() => {
  document.removeEventListener('mousemove', onMouseMove)
  document.removeEventListener('mouseup', onMouseUp)
})

/** 取某实例的拖拽预览（用于 EventBlock 显示） */
function getPreview(instance: EventInstance): { previewTop: number, previewHeight: number } | undefined {
  if (!preview.value)
    return undefined
  const key = instance.event.id + instance.instanceStart
  if (preview.value.key !== key)
    return undefined
  return {
    previewTop: preview.value.top,
    previewHeight: preview.value.height,
  }
}
</script>

<template>
  <div class="flex overflow-x-auto">
    <!-- 小时轴 -->
    <div class="w-12 shrink-0 select-none" :style="{ height: `${totalHeight}px` }">
      <div
        v-for="h in hours"
        :key="h"
        class="relative border-t border-border pr-1 text-right text-[10px] text-text-muted"
        :style="{ height: `${HOUR_HEIGHT}px` }"
      >
        <span class="absolute -top-1.5 right-1">{{ String(h).padStart(2, '0') }}:00</span>
      </div>
    </div>

    <!-- 日期列 -->
    <div class="flex flex-1">
      <div
        v-for="(day, idx) in days"
        :key="idx"
        :ref="(el) => setColumnRef(el, idx)"
        class="relative flex-1 border-l border-border"
        :style="{ height: `${totalHeight}px` }"
      >
        <!-- 列头（周视图显示星期） -->
        <div
          v-if="days.length > 1"
          class="sticky top-0 z-30 -mb-1 border-b border-border bg-bg-primary/90 py-1 text-center text-xs backdrop-blur"
          :class="isDateToday(day) ? 'font-bold text-accent' : 'text-text-secondary'"
        >
          {{ dowLabel(day) }}
          <span class="ml-1">{{ day.date() }}</span>
        </div>

        <!-- 小时网格线 -->
        <div
          v-for="h in hours"
          :key="h"
          class="border-t border-border/60"
          :style="{ height: `${HOUR_HEIGHT}px` }"
        />

        <!-- 日程块 -->
        <EventBlock
          v-for="ev in eventsByDay[idx]"
          :key="ev.event.id + ev.instanceStart"
          :instance="ev"
          :day-start="day.startOf('day')"
          :preview-top="getPreview(ev)?.previewTop"
          :preview-height="getPreview(ev)?.previewHeight"
          @click="emit('eventClick', ev)"
          @drag-start="onStartMove"
          @resize-start="onStartResize"
        />

        <!-- 当前时间线 -->
        <CurrentTimeLine :day-start="day.startOf('day')" />
      </div>
    </div>
  </div>
</template>
