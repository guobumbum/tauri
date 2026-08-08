<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useSettingsStore } from '@/stores/settings'
import { type Dayjs, isSameDay, isToday } from '@/utils/date'

const props = defineProps<{ modelValue: Dayjs }>()
const emit = defineEmits<{ 'update:modelValue': [Dayjs] }>()

const settings = useSettingsStore()

const viewMonth = ref<Dayjs>(props.modelValue.startOf('month'))

watch(
  () => props.modelValue,
  (v) => {
    if (!v.isSame(viewMonth.value, 'month')) {
      viewMonth.value = v.startOf('month')
    }
  },
)

const weekStart = computed(() => settings.settings.weekStart)

const weekLabels = computed(() => {
  const base = ['一', '二', '三', '四', '五', '六', '日']
  return weekStart.value === 1 ? base : ['日', ...base.slice(0, 6)]
})

const cells = computed<Dayjs[]>(() => {
  const first = viewMonth.value.startOf('month')
  const startDow = first.day() // 0=周日 … 6=周六
  const offset
    = weekStart.value === 1 ? (startDow === 0 ? 6 : startDow - 1) : startDow
  const gridStart = first.subtract(offset, 'day')
  return Array.from({ length: 42 }, (_, i) => gridStart.add(i, 'day'))
})

function inCurrentMonth(d: Dayjs): boolean {
  return d.isSame(viewMonth.value, 'month')
}

function select(d: Dayjs) {
  emit('update:modelValue', d)
}

function prevMonth() {
  viewMonth.value = viewMonth.value.subtract(1, 'month')
}

function nextMonth() {
  viewMonth.value = viewMonth.value.add(1, 'month')
}

const monthLabel = computed(() => viewMonth.value.format('YYYY年 M月'))
</script>

<template>
  <div class="select-none">
    <div class="mb-2 flex items-center justify-between">
      <span class="text-sm font-medium">{{ monthLabel }}</span>
      <div class="flex gap-1">
        <button
          class="flex h-6 w-6 items-center justify-center rounded text-text-secondary hover:bg-bg-tertiary hover:text-text-primary"
          @click="prevMonth"
        >
          ‹
        </button>
        <button
          class="flex h-6 w-6 items-center justify-center rounded text-text-secondary hover:bg-bg-tertiary hover:text-text-primary"
          @click="nextMonth"
        >
          ›
        </button>
      </div>
    </div>

    <div class="grid grid-cols-7 gap-0.5 text-center">
      <div
        v-for="(w, i) in weekLabels"
        :key="i"
        class="py-1 text-xs text-text-muted"
      >
        {{ w }}
      </div>
      <button
        v-for="(d, i) in cells"
        :key="i"
        class="aspect-square rounded text-xs transition"
        :class="[
          inCurrentMonth(d) ? 'text-text-primary' : 'text-text-muted opacity-40',
          isToday(d) ? 'font-bold ring-1 ring-accent' : '',
          isSameDay(d, props.modelValue) ? 'bg-accent text-white' : 'hover:bg-bg-tertiary',
        ]"
        @click="select(d)"
      >
        {{ d.date() }}
      </button>
    </div>
  </div>
</template>
