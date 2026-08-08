<script setup lang="ts">
import type { Dayjs } from 'dayjs'
import type { EventInstance } from '@/types/event'
import { computed } from 'vue'
import { HOUR_HEIGHT } from '@/utils/constants'
import { toLocal } from '@/utils/date'

const props = defineProps<{
  instance: EventInstance
  /** 列所在日的本地起始 00:00 */
  dayStart: Dayjs
  /** 拖拽预览的新 top（像素），null=未拖拽 */
  previewTop?: number | null
  /** 拖拽预览的新高度（像素），null=未拉伸 */
  previewHeight?: number | null
}>()

const emit = defineEmits<{
  click: [EventInstance]
  /** 开始拖拽移动 */
  dragStart: [EventInstance, MouseEvent]
  /** 开始拉伸结束时间 */
  resizeStart: [EventInstance, MouseEvent]
}>()

const layout = computed(() => {
  const start = toLocal(props.instance.instanceStart)
  const dayStartLocal = props.dayStart
  let startMin = start.diff(dayStartLocal, 'minute')
  let endMin: number
  if (props.instance.instanceEnd) {
    endMin = toLocal(props.instance.instanceEnd).diff(dayStartLocal, 'minute')
  }
  else {
    endMin = startMin + 60
  }
  startMin = Math.max(0, startMin)
  endMin = Math.min(24 * 60, endMin)
  if (endMin <= startMin)
    endMin = startMin + 30

  const top = (startMin / 60) * HOUR_HEIGHT
  const height = Math.max(20, ((endMin - startMin) / 60) * HOUR_HEIGHT - 2)
  return { top, height }
})

/** 实际渲染位置：拖拽预览优先 */
const renderTop = computed(() => props.previewTop ?? layout.value.top)
const renderHeight = computed(() => props.previewHeight ?? layout.value.height)

const isPreviewing = computed(() => props.previewTop != null || props.previewHeight != null)

const timeLabel = computed(() => {
  const s = toLocal(props.instance.instanceStart)
  if (props.instance.instanceEnd) {
    const e = toLocal(props.instance.instanceEnd)
    return `${s.format('HH:mm')} - ${e.format('HH:mm')}`
  }
  return s.format('HH:mm')
})

function onDragStart(e: MouseEvent) {
  if (props.instance.event.allDay)
    return
  emit('dragStart', props.instance, e)
}

function onResizeStart(e: MouseEvent) {
  e.stopPropagation()
  e.preventDefault()
  emit('resizeStart', props.instance, e)
}
</script>

<template>
  <div
    class="absolute left-1 right-1 cursor-grab overflow-hidden rounded-md border-l-2 px-1.5 py-0.5 text-left text-xs transition-shadow active:cursor-grabbing"
    :class="isPreviewing ? 'z-20 opacity-80 shadow-lg' : 'hover:z-10 hover:shadow-md'"
    :style="{
      top: `${renderTop}px`,
      height: `${renderHeight}px`,
      backgroundColor: `${instance.event.color}22`,
      borderLeftColor: instance.event.color,
      color: 'var(--text-primary)',
    }"
    @mousedown="onDragStart"
    @click.stop="emit('click', instance)"
  >
    <div class="truncate font-medium" :style="{ color: instance.event.color }">
      {{ instance.event.title }}
    </div>
    <div class="truncate text-[10px] text-text-muted">
      {{ instance.event.allDay ? '全天' : timeLabel }}
    </div>

    <!-- 底部 resize handle -->
    <div
      v-if="!instance.event.allDay"
      class="absolute inset-x-0 bottom-0 h-1.5 cursor-ns-resize"
      @mousedown="onResizeStart"
    />
  </div>
</template>
