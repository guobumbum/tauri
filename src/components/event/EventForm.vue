<script setup lang="ts">
import type { UpdateEventDto } from '@/types/event'
import { computed, ref, watch } from 'vue'
import { useEvents } from '@/composables/useEvents'
import { useChecklistStore } from '@/stores/checklist'
import { useTagsStore } from '@/stores/tags'
import { useUiStore } from '@/stores/ui'
import { getColorForCategory } from '@/utils/categoryColors'
import { DEFAULT_EVENT_COLOR, EVENT_COLORS, REMINDER_OFFSETS } from '@/utils/constants'
import { dayjs, toLocalInput, toUtcIso } from '@/utils/date'
import { describeRrule, RRULE_PRESETS } from '@/utils/rrule'

const ui = useUiStore()
const { update, remove } = useEvents()
const tags = useTagsStore()
const checklist = useChecklistStore()

const title = ref('')
const description = ref('')
const location = ref('')
const allDay = ref(false)
const startInput = ref('')
const endInput = ref('')
const color = ref(DEFAULT_EVENT_COLOR)
const category = ref('')
const reminders = ref<number[]>([])
const selectedTagIds = ref<string[]>([])
const rrule = ref<string | null>(null)
const isRecurringInstance = ref(false)
const submitting = ref(false)
const deleting = ref(false)
const newChecklistContent = ref('')
const colorManuallySet = ref(false)

const editing = computed(() => ui.editingEvent)

const rruleLabel = computed(() => describeRrule(rrule.value))

// 打开编辑时加载数据 + 该日程已关联的标签
watch(
  editing,
  async (inst) => {
    if (!inst)
      return
    const ev = inst.event
    title.value = ev.title
    description.value = ev.description
    location.value = ev.location
    allDay.value = ev.allDay
    color.value = ev.color || DEFAULT_EVENT_COLOR
    category.value = ev.category
    startInput.value = toLocalInput(dayjs(inst.instanceStart))
    endInput.value = inst.instanceEnd ? toLocalInput(dayjs(inst.instanceEnd)) : ''
    reminders.value = []
    rrule.value = ev.rrule
    isRecurringInstance.value = inst.isRecurringInstance
    // 加载该日程的标签
    selectedTagIds.value = await tags.getEventTags(ev.id)
    // 加载子任务
    await checklist.fetchItems(ev.id)
    newChecklistContent.value = ''
    colorManuallySet.value = false
  },
)

// 分类变化时自动配色（编辑已有日程时不覆盖原有颜色，仅用户主动改分类时触发）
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

function startIso(): string {
  if (allDay.value)
    return toUtcIso(dayjs(startInput.value).startOf('day'))
  return toUtcIso(dayjs(startInput.value))
}

function endIso(): string | null {
  if (allDay.value)
    return null
  if (!endInput.value)
    return null
  return toUtcIso(dayjs(endInput.value))
}

function toggleReminder(off: number) {
  const idx = reminders.value.indexOf(off)
  if (idx >= 0)
    reminders.value.splice(idx, 1)
  else
    reminders.value.push(off)
}

function toggleTag(id: string) {
  const idx = selectedTagIds.value.indexOf(id)
  if (idx >= 0)
    selectedTagIds.value.splice(idx, 1)
  else
    selectedTagIds.value.push(id)
}

async function save() {
  if (!editing.value || !title.value.trim() || submitting.value)
    return
  submitting.value = true
  const dto: UpdateEventDto = {
    title: title.value.trim(),
    description: description.value,
    location: location.value,
    startTime: startIso(),
    endTime: endIso(),
    allDay: allDay.value,
    color: color.value,
    category: category.value,
    rrule: rrule.value,
  }
  const ev = await update(editing.value.event.id, dto)
  if (ev) {
    // 同步标签关联
    await tags.setEventTags(ev.id, selectedTagIds.value)
    ui.closeEventEditor()
  }
  submitting.value = false
}

async function onDelete() {
  if (!editing.value || deleting.value)
    return
  deleting.value = true
  const ok = await remove(editing.value.event.id)
  deleting.value = false
  if (ok)
    ui.closeEventEditor()
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape') {
    ui.closeEventEditor()
  }
  else if (e.key === 'Enter' && (e.metaKey || e.ctrlKey)) {
    e.preventDefault()
    save()
  }
}

/** 结束时间不能早于开始 */
const endInvalid = computed(() => {
  if (allDay.value || !endInput.value)
    return false
  return dayjs(endInput.value).isBefore(dayjs(startInput.value))
})

/** 子任务完成进度 */
const checklistProgress = computed(() => {
  if (checklist.items.length === 0)
    return null
  const done = checklist.items.filter(i => i.completed).length
  return `${done}/${checklist.items.length}`
})

async function addChecklistItem() {
  const content = newChecklistContent.value.trim()
  if (!content)
    return
  await checklist.create(content)
  newChecklistContent.value = ''
}

function onChecklistKeydown(e: KeyboardEvent) {
  if (e.key === 'Enter') {
    e.preventDefault()
    addChecklistItem()
  }
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="editing"
      class="fixed inset-0 z-50 flex items-start justify-center overflow-y-auto bg-black/30 py-10"
      @click.self="ui.closeEventEditor()"
      @keydown="onKeydown"
    >
      <div class="w-full max-w-lg rounded-xl border border-border bg-bg-primary p-6 shadow-2xl">
        <input
          v-model="title"
          type="text"
          placeholder="标题"
          class="w-full bg-transparent text-xl outline-none placeholder:text-text-muted"
        >

        <div class="mt-5 space-y-3 text-sm">
          <!-- 全天开关 -->
          <label class="flex items-center justify-between">
            <span class="text-text-muted">全天</span>
            <input
              v-model="allDay"
              type="checkbox"
              class="h-4 w-4 accent-[var(--accent)]"
            >
          </label>

          <!-- 时间 -->
          <div class="flex items-center gap-3">
            <span class="w-14 shrink-0 text-text-muted">{{ allDay ? '日期' : '开始' }}</span>
            <input
              v-model="startInput"
              :type="allDay ? 'date' : 'datetime-local'"
              class="flex-1 rounded-md border border-border bg-bg-secondary px-2 py-1.5 outline-none focus:border-accent"
            >
          </div>
          <div v-if="!allDay" class="flex items-center gap-3">
            <span class="w-14 shrink-0 text-text-muted">结束</span>
            <input
              v-model="endInput"
              type="datetime-local"
              class="flex-1 rounded-md border px-2 py-1.5 outline-none focus:border-accent"
              :class="endInvalid ? 'border-danger bg-bg-secondary' : 'border-border bg-bg-secondary'"
            >
          </div>
          <p v-if="endInvalid" class="ml-14 text-xs text-danger">
            结束时间不能早于开始时间
          </p>

          <!-- 地点 -->
          <div class="flex items-center gap-3">
            <span class="w-14 shrink-0 text-text-muted">地点</span>
            <input
              v-model="location"
              type="text"
              placeholder="可选"
              class="flex-1 rounded-md border border-border bg-bg-secondary px-2 py-1.5 outline-none focus:border-accent"
            >
          </div>

          <!-- 分类 -->
          <div class="flex items-center gap-3">
            <span class="w-14 shrink-0 text-text-muted">分类</span>
            <input
              v-model="category"
              type="text"
              placeholder="可选"
              class="flex-1 rounded-md border border-border bg-bg-secondary px-2 py-1.5 outline-none focus:border-accent"
            >
          </div>

          <!-- 备注 -->
          <div class="flex gap-3">
            <span class="w-14 shrink-0 text-text-muted">备注</span>
            <textarea
              v-model="description"
              rows="2"
              placeholder="可选"
              class="flex-1 resize-none rounded-md border border-border bg-bg-secondary px-2 py-1.5 outline-none focus:border-accent"
            />
          </div>

          <!-- 颜色 -->
          <div class="flex items-center gap-3">
            <span class="w-14 shrink-0 text-text-muted">颜色</span>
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

          <!-- 提醒 -->
          <div class="flex items-start gap-3">
            <span class="w-14 shrink-0 pt-1.5 text-text-muted">提醒</span>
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

          <!-- 标签 -->
          <div class="flex items-start gap-3">
            <span class="w-14 shrink-0 pt-1.5 text-text-muted">标签</span>
            <div class="flex flex-1 flex-wrap gap-1">
              <button
                v-for="tag in tags.tags"
                :key="tag.id"
                class="flex items-center gap-1 rounded-md px-2 py-1 text-xs transition"
                :class="selectedTagIds.includes(tag.id)
                  ? 'ring-1 ring-accent'
                  : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
                :style="selectedTagIds.includes(tag.id) ? { backgroundColor: `${tag.color}22`, color: tag.color } : {}"
                @click="toggleTag(tag.id)"
              >
                <span
                  class="h-1.5 w-1.5 rounded-full"
                  :style="{ backgroundColor: tag.color }"
                />
                {{ tag.name }}
              </button>
              <span v-if="tags.tags.length === 0" class="text-xs text-text-muted">
                暂无标签（在侧边栏管理）
              </span>
            </div>
          </div>

          <!-- 重复 -->
          <div class="flex items-center gap-3">
            <span class="w-14 shrink-0 text-text-muted">重复</span>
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
          <p v-if="isRecurringInstance" class="ml-14 text-xs text-text-muted">
            当前为重复日程实例（{{ rruleLabel }}），修改将更新全部实例
          </p>
        </div>

        <!-- 子任务 -->
        <div class="mt-4 border-t border-border pt-4">
          <div class="mb-2 flex items-center justify-between">
            <span class="text-sm font-medium text-text-muted">子任务</span>
            <span v-if="checklistProgress" class="text-xs text-text-muted">{{ checklistProgress }}</span>
          </div>

          <!-- 子任务列表 -->
          <ul v-if="checklist.items.length" class="mb-2 space-y-1">
            <li
              v-for="item in checklist.items"
              :key="item.id"
              class="group flex items-center gap-2 rounded px-1 py-1"
            >
              <button
                class="flex h-4 w-4 shrink-0 items-center justify-center rounded border transition"
                :class="item.completed
                  ? 'border-accent bg-accent text-white'
                  : 'border-border hover:border-accent'"
                @click="checklist.toggle(item.id)"
              >
                <svg v-if="item.completed" class="h-2.5 w-2.5" viewBox="0 0 10 10" fill="none">
                  <path d="M2 5L4 7L8 3" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
                </svg>
              </button>
              <span
                class="flex-1 text-sm"
                :class="item.completed ? 'text-text-muted line-through' : 'text-text-primary'"
              >
                {{ item.content }}
              </span>
              <button
                class="text-text-muted opacity-0 transition hover:text-danger group-hover:opacity-100"
                @click="checklist.remove(item.id)"
              >
                ×
              </button>
            </li>
          </ul>

          <!-- 新建子任务输入 -->
          <div class="flex items-center gap-2">
            <span class="text-text-muted">+</span>
            <input
              v-model="newChecklistContent"
              type="text"
              placeholder="添加子任务…（回车确认）"
              class="flex-1 bg-transparent text-sm outline-none placeholder:text-text-muted"
              @keydown="onChecklistKeydown"
            >
          </div>
        </div>

        <!-- 操作栏 -->
        <div class="mt-6 flex items-center justify-between">
          <button
            class="rounded-md px-3 py-1.5 text-sm text-danger transition hover:bg-danger/10"
            :disabled="deleting"
            @click="onDelete"
          >
            删除
          </button>
          <div class="flex gap-2">
            <button
              class="rounded-md px-3 py-1.5 text-sm text-text-secondary hover:bg-bg-tertiary"
              @click="ui.closeEventEditor()"
            >
              取消
            </button>
            <button
              class="rounded-md bg-accent px-4 py-1.5 text-sm font-medium text-white transition hover:bg-accent-hover disabled:opacity-50"
              :disabled="!title.trim() || submitting || endInvalid"
              @click="save"
            >
              保存
            </button>
          </div>
        </div>
      </div>
    </div>
  </Teleport>
</template>
