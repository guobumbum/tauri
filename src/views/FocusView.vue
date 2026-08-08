<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { useFocusStore } from '@/stores/focus'
import { useUiStore } from '@/stores/ui'

const focus = useFocusStore()
const ui = useUiStore()

const durations = [25, 15, 5, 50]
const reportRange = ref(7)
const showReport = ref(false)

const circleSize = 200
const stroke = 8
const radius = (circleSize - stroke) / 2
const circumference = 2 * Math.PI * radius
const dashOffset = computed(() => circumference * (1 - focus.progress))

const labelInput = ref('')

function onStart() {
  focus.start(focus.durationMin, labelInput.value || undefined)
  ui.addToast('专注开始，加油！', 'success', 2000)
}

function onStop() {
  focus.stop()
  ui.addToast('专注已中断', 'info', 2000)
}

async function showReportTab() {
  showReport.value = true
  await focus.fetchReportStats(reportRange.value)
}

async function changeRange(days: number) {
  reportRange.value = days
  await focus.fetchReportStats(days)
}

/** 事项分布柱状图：最大值归一化 */
const labelBarMax = computed(() => {
  return Math.max(1, ...focus.labelStats.map(s => s.totalMinutes))
})

/** 近7天趋势：补全空日期 */
const dailyChart = computed(() => {
  const today = new Date()
  const result: { date: string, label: string, minutes: number, count: number }[] = []
  const map = new Map(focus.dailyStats.map(d => [d.date, d]))

  for (let i = reportRange.value - 1; i >= 0; i--) {
    const d = new Date(today)
    d.setDate(d.getDate() - i)
    const key = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`
    const stat = map.get(key)
    const label = `${d.getMonth() + 1}/${d.getDate()}`
    result.push({
      date: key,
      label,
      minutes: stat?.totalMinutes ?? 0,
      count: stat?.count ?? 0,
    })
  }
  return result
})

const dailyBarMax = computed(() => Math.max(1, ...dailyChart.value.map(d => d.minutes)))

onMounted(() => {
  focus.fetchStats()
})

onUnmounted(() => {
  if (focus.running)
    focus.stop()
})
</script>

<template>
  <section class="mx-auto flex h-full max-w-3xl flex-col overflow-y-auto p-6">
    <!-- 计时器区 -->
    <div v-if="!showReport" class="flex flex-col items-center">
      <h1 class="mb-2 text-2xl font-semibold">
        番茄专注
      </h1>
      <p class="mb-8 text-sm text-text-secondary">
        专注当下，一次只做一件事
      </p>

      <!-- 专注事项输入 -->
      <div v-if="!focus.running" class="mb-6 flex w-full max-w-xs items-center gap-2">
        <input
          v-model="labelInput"
          type="text"
          list="focus-label-suggestions"
          placeholder="正在专注做什么？（可选）"
          class="flex-1 rounded-md border border-border bg-bg-secondary px-3 py-2 text-sm outline-none focus:border-accent"
        >
        <datalist id="focus-label-suggestions">
          <option value="写代码" />
          <option value="阅读" />
          <option value="写文档" />
          <option value="学习" />
          <option value="运动" />
          <option value="冥想" />
        </datalist>
      </div>

      <!-- 计时圆环 -->
      <div class="relative mb-8" :style="{ width: `${circleSize}px`, height: `${circleSize}px` }">
        <svg :width="circleSize" :height="circleSize" class="-rotate-90">
          <circle
            :cx="circleSize / 2"
            :cy="circleSize / 2"
            :r="radius"
            fill="none"
            stroke="var(--border)"
            :stroke-width="stroke"
          />
          <circle
            :cx="circleSize / 2"
            :cy="circleSize / 2"
            :r="radius"
            fill="none"
            stroke="var(--accent)"
            :stroke-width="stroke"
            stroke-linecap="round"
            :stroke-dasharray="circumference"
            :stroke-dashoffset="dashOffset"
            class="transition-all duration-1000 ease-linear"
          />
        </svg>
        <div class="absolute inset-0 flex flex-col items-center justify-center">
          <span class="text-4xl font-light tabular-nums">{{ focus.remainingLabel }}</span>
          <span v-if="focus.running" class="mt-1 text-xs text-text-muted">
            {{ labelInput || '专注中' }}
          </span>
          <span v-else class="mt-1 text-xs text-text-muted">准备开始</span>
        </div>
      </div>

      <!-- 时长选择 -->
      <div v-if="!focus.running" class="mb-6 flex gap-2">
        <button
          v-for="d in durations"
          :key="d"
          class="rounded-md px-3 py-1.5 text-sm transition"
          :class="focus.durationMin === d
            ? 'bg-accent text-white'
            : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
          @click="focus.durationMin = d"
        >
          {{ d }}分钟
        </button>
      </div>

      <!-- 控制按钮 -->
      <div class="mb-8 flex gap-3">
        <button
          v-if="!focus.running"
          class="rounded-lg bg-accent px-8 py-2.5 text-sm font-medium text-white transition hover:bg-accent-hover"
          @click="onStart"
        >
          开始专注
        </button>
        <button
          v-else
          class="rounded-lg bg-danger px-8 py-2.5 text-sm font-medium text-white transition hover:opacity-80"
          @click="onStop"
        >
          中止
        </button>
      </div>

      <!-- 快速统计 -->
      <div class="grid w-full max-w-md grid-cols-2 gap-4">
        <div class="rounded-lg border border-border bg-bg-secondary p-4 text-center">
          <p class="text-2xl font-semibold">
            {{ focus.stats.todayMinutes }}
          </p>
          <p class="text-xs text-text-muted">
            今日专注（分钟）/ {{ focus.stats.todayCount }}次
          </p>
        </div>
        <div class="rounded-lg border border-border bg-bg-secondary p-4 text-center">
          <p class="text-2xl font-semibold">
            {{ focus.stats.totalMinutes }}
          </p>
          <p class="text-xs text-text-muted">
            累计专注（分钟）/ {{ focus.stats.totalCount }}次
          </p>
        </div>
      </div>

      <button
        class="mt-6 text-sm text-accent hover:underline"
        @click="showReportTab"
      >
        查看统计报表 →
      </button>
    </div>

    <!-- 统计报表区 -->
    <div v-else>
      <div class="mb-6 flex items-center justify-between">
        <h1 class="text-2xl font-semibold">
          专注统计报表
        </h1>
        <button
          class="text-sm text-accent hover:underline"
          @click="showReport = false"
        >
          ← 返回计时器
        </button>
      </div>

      <!-- 时间范围 -->
      <div class="mb-6 flex gap-2">
        <button
          v-for="d in [7, 14, 30]"
          :key="d"
          class="rounded-md px-3 py-1.5 text-sm transition"
          :class="reportRange === d
            ? 'bg-accent text-white'
            : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
          @click="changeRange(d)"
        >
          近{{ d }}天
        </button>
      </div>

      <!-- 按事项分布 -->
      <div class="mb-8">
        <h2 class="mb-3 text-sm font-medium text-text-muted">
          事项分布
        </h2>
        <div v-if="focus.labelStats.length === 0" class="py-8 text-center text-sm text-text-muted">
          暂无专注记录
        </div>
        <div v-else class="space-y-2">
          <div
            v-for="item in focus.labelStats"
            :key="item.label"
            class="flex items-center gap-3"
          >
            <span class="w-20 shrink-0 truncate text-sm">{{ item.label }}</span>
            <div class="flex-1 overflow-hidden rounded-full bg-bg-tertiary">
              <div
                class="h-6 rounded-full bg-accent transition-all duration-500"
                :style="{ width: `${(item.totalMinutes / labelBarMax) * 100}%` }"
              />
            </div>
            <span class="w-16 shrink-0 text-right text-xs text-text-muted">
              {{ item.totalMinutes }}分 / {{ item.count }}次
            </span>
          </div>
        </div>
      </div>

      <!-- 按日期趋势 -->
      <div>
        <h2 class="mb-3 text-sm font-medium text-text-muted">
          每日趋势
        </h2>
        <div v-if="dailyChart.every(d => d.minutes === 0)" class="py-8 text-center text-sm text-text-muted">
          暂无专注记录
        </div>
        <div v-else class="flex items-end gap-1" :style="{ height: '160px' }">
          <div
            v-for="day in dailyChart"
            :key="day.date"
            class="flex flex-1 flex-col items-center justify-end"
            :style="{ height: '100%' }"
          >
            <span v-if="day.minutes > 0" class="mb-1 text-[10px] text-text-muted">{{ day.minutes }}</span>
            <div
              class="w-full rounded-t bg-accent/70 transition-all duration-500 hover:bg-accent"
              :style="{
                height: `${Math.max(2, (day.minutes / dailyBarMax) * 120)}px`,
                minHeight: day.minutes > 0 ? '4px' : '0',
              }"
              :title="`${day.label}: ${day.minutes}分钟 / ${day.count}次`"
            />
            <span class="mt-1 text-[10px] text-text-muted">{{ day.label }}</span>
          </div>
        </div>
      </div>
    </div>
  </section>
</template>
