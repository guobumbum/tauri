<script setup lang="ts">
import type { CreateEventDto } from '@/types/event'
import { computed, ref, watch } from 'vue'
import { useEvents } from '@/composables/useEvents'
import { useUiStore } from '@/stores/ui'
import { getColorForCategory } from '@/utils/categoryColors'
import { DEFAULT_EVENT_COLOR, EVENT_COLORS, REMINDER_OFFSETS } from '@/utils/constants'
import { dayjs, type Dayjs, toUtcIso } from '@/utils/date'
import { parseNaturalLanguage } from '@/utils/nlp'
import { RRULE_PRESETS } from '@/utils/rrule'

const ui = useUiStore()
const { create } = useEvents()

type Duration = 30 | 60 | 120 | 'allday'

const title = ref('')
const startInput = ref('')
const duration = ref<Duration>(60)
const color = ref(DEFAULT_EVENT_COLOR)
const category = ref('')
const reminders = ref<number[]>([15])
const rrule = ref<string | null>(null)
const submitting = ref(false)
/** 自然语言解析预览 */
const nlpPreview = ref('')
/** 用户是否手动选了颜色 */
const colorManuallySet = ref(false)

/** datetime-local input 的值格式 */
function toLocalInput(d: Dayjs): string {
  return d.format('YYYY-MM-DDTHH:mm')
}

/** 下一个整点（如 14:23 → 15:00） */
function nextHour(): Dayjs {
  return dayjs().add(1, 'hour').startOf('hour')
}

// 弹窗打开时重置为默认值
watch(
  () => ui.quickCreateOpen,
  (open) => {
    if (open) {
      title.value = ''
      startInput.value = toLocalInput(nextHour())
      duration.value = 60
      color.value = DEFAULT_EVENT_COLOR
      category.value = ''
      reminders.value = [15]
      rrule.value = null
      nlpPreview.value = ''
      colorManuallySet.value = false
    }
  },
)

// 分类变化时自动配色（若用户未手动选颜色）
watch(category, (val) => {
  if (colorManuallySet.value)
    return
  const c = getColorForCategory(val)
  if (c)
    color.value = c
})

function selectColor(c: string) {
  color.value = c
  colorManuallySet.value = true
}

// 自然语言解析：输入含时间关键词时尝试解析
watch(title, (val) => {
  const keywords = ['今天', '明天', '后天', '下周', '周', '上午', '下午', '点', '：', ':', '全天', '小时', '分钟']
  const hasKeyword = keywords.some(k => val.includes(k))
  if (!hasKeyword || val.length < 3) {
    nlpPreview.value = ''
    return
  }
  const parsed = parseNaturalLanguage(val)
  if (parsed.startTime) {
    startInput.value = toLocalInput(parsed.startTime)
    if (parsed.allDay) {
      duration.value = 'allday'
    }
    else if (parsed.durationMin) {
      duration.value = (parsed.durationMin === 30 ? 30 : parsed.durationMin === 60 ? 60 : parsed.durationMin === 120 ? 120 : 60) as Duration
    }
    nlpPreview.value = `解析：${parsed.startTime.format('M月D日 HH:mm')}${parsed.allDay ? ' 全天' : ''}${parsed.title !== val ? ` · ${parsed.title}` : ''}`
  }
  else {
    nlpPreview.value = ''
  }
})

const endIso = computed<string | null>(() => {
  if (duration.value === 'allday')
    return null
  const start = dayjs(startInput.value)
  return toUtcIso(start.add(duration.value, 'minute'))
})

const startIso = computed(() => toUtcIso(dayjs(startInput.value)))

function toggleReminder(off: number) {
  const idx = reminders.value.indexOf(off)
  if (idx >= 0)
    reminders.value.splice(idx, 1)
  else
    reminders.value.push(off)
}

async function submit() {
  if (!title.value.trim() || submitting.value)
    return
  submitting.value = true
  // 若自然语言解析出标题，用解析结果
  let finalTitle = title.value.trim()
  const keywords = ['今天', '明天', '后天', '下周', '周', '上午', '下午', '点', '：', ':', '全天', '小时', '分钟']
  if (keywords.some(k => finalTitle.includes(k)) && finalTitle.length >= 3) {
    const parsed = parseNaturalLanguage(finalTitle)
    if (parsed.title && parsed.title !== finalTitle)
      finalTitle = parsed.title
  }
  const dto: CreateEventDto = {
    title: finalTitle,
    startTime: startIso.value,
    endTime: duration.value === 'allday' ? null : endIso.value,
    allDay: duration.value === 'allday',
    color: color.value,
    category: category.value || undefined,
    reminders: reminders.value.length ? reminders.value : undefined,
    rrule: rrule.value,
  }
  const ev = await create(dto)
  submitting.value = false
  if (ev)
    ui.closeQuickCreate()
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Enter' && !e.shiftKey) {
    e.preventDefault()
    submit()
  }
  else if (e.key === 'Escape') {
    ui.closeQuickCreate()
  }
}

function openFullForm() {
  // 先关闭快速新建，再以新建全量模式打开（携带已填数据通过 store 传递较重，M2 简化为直接打开空白全量表单）
  ui.closeQuickCreate()
  // TODO: 携带已填数据 → 暂直接关闭，用户可在 EventForm 中重填
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="ui.quickCreateOpen"
      class="fixed inset-0 z-50 flex items-start justify-center bg-black/30 pt-32"
      @click.self="ui.closeQuickCreate()"
    >
      <div
        class="w-full max-w-md rounded-xl border border-border bg-bg-primary p-5 shadow-2xl"
        @keydown="onKeydown"
      >
        <input
          v-model="title"
          type="text"
          placeholder="记一笔…支持自然语言，如“明天下午3点开会”"
          class="w-full bg-transparent text-lg outline-none placeholder:text-text-muted"
          autofocus
        >

        <!-- 自然语言解析预览 -->
        <p v-if="nlpPreview" class="mt-1 text-xs text-accent">
          {{ nlpPreview }}
        </p>

        <div class="mt-4 flex items-center gap-3 text-sm">
          <span class="w-12 shrink-0 text-text-muted">开始</span>
          <input
            v-model="startInput"
            type="datetime-local"
            class="flex-1 rounded-md border border-border bg-bg-secondary px-2 py-1.5 outline-none focus:border-accent"
          >
        </div>

        <div class="mt-3 flex items-center gap-2 text-sm">
          <span class="w-12 shrink-0 text-text-muted">时长</span>
          <div class="flex flex-1 gap-1">
            <button
              v-for="d in ([30, 60, 120, 'allday'] as Duration[])"
              :key="d"
              class="rounded-md px-2.5 py-1 transition"
              :class="duration === d
                ? 'bg-accent text-white'
                : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
              @click="duration = d"
            >
              {{ d === 'allday' ? '全天' : d === 60 ? '1小时' : `${d}分钟` }}
            </button>
          </div>
        </div>

        <div class="mt-3 flex items-center gap-2 text-sm">
          <span class="w-12 shrink-0 text-text-muted">分类</span>
          <input
            v-model="category"
            type="text"
            list="category-suggestions"
            placeholder="可选"
            class="flex-1 rounded-md border border-border bg-bg-secondary px-2 py-1 text-sm outline-none focus:border-accent"
          >
          <datalist id="category-suggestions">
            <option value="工作" />
            <option value="生活" />
            <option value="学习" />
            <option value="个人" />
          </datalist>
        </div>

        <div class="mt-3 flex items-center gap-2 text-sm">
          <span class="w-12 shrink-0 text-text-muted">颜色</span>
          <div class="flex flex-1 gap-1.5">
            <button
              v-for="c in EVENT_COLORS"
              :key="c"
              class="h-5 w-5 rounded-full transition"
              :class="color === c ? 'ring-2 ring-offset-2 ring-offset-bg-primary ring-accent' : ''"
              :style="{ backgroundColor: c }"
              @click="selectColor(c)"
            />
          </div>
        </div>

        <div class="mt-3 flex items-center gap-2 text-sm">
          <span class="w-12 shrink-0 text-text-muted">重复</span>
          <div class="flex flex-1 flex-wrap gap-1">
            <button
              v-for="preset in RRULE_PRESETS"
              :key="preset.label"
              class="rounded-md px-2 py-1 text-xs transition"
              :class="rrule === preset.value
                ? 'bg-accent text-white'
                : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
              @click="rrule = preset.value"
            >
              {{ preset.label }}
            </button>
          </div>
        </div>

        <div class="mt-3 flex items-start gap-2 text-sm">
          <span class="w-12 shrink-0 pt-1.5 text-text-muted">提醒</span>
          <div class="flex flex-1 flex-wrap gap-1">
            <button
              v-for="off in REMINDER_OFFSETS"
              :key="off"
              class="rounded-md px-2 py-1 text-xs transition"
              :class="reminders.includes(off)
                ? 'bg-accent text-white'
                : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
              @click="toggleReminder(off)"
            >
              {{ off === 0 ? '准时' : off < 60 ? `${off}分钟` : off === 60 ? '1小时' : off === 120 ? '2小时' : '1天' }}
            </button>
          </div>
        </div>

        <div class="mt-5 flex items-center justify-between">
          <button
            class="text-xs text-text-muted hover:text-text-primary"
            @click="openFullForm"
          >
            更多选项
          </button>
          <div class="flex gap-2">
            <button
              class="rounded-md px-3 py-1.5 text-sm text-text-secondary hover:bg-bg-tertiary"
              @click="ui.closeQuickCreate()"
            >
              取消
            </button>
            <button
              class="rounded-md bg-accent px-4 py-1.5 text-sm font-medium text-white transition hover:bg-accent-hover disabled:opacity-50"
              :disabled="!title.trim() || submitting"
              @click="submit"
            >
              保存
            </button>
          </div>
        </div>
      </div>
    </div>
  </Teleport>
</template>
