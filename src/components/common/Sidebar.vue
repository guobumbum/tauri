<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import MiniCalendar from '@/components/calendar/MiniCalendar.vue'
import WeatherWidget from '@/components/weather/WeatherWidget.vue'
import { useTagsStore } from '@/stores/tags'
import { useUiStore } from '@/stores/ui'
import { EVENT_COLORS } from '@/utils/constants'

const ui = useUiStore()
const tags = useTagsStore()
const router = useRouter()

const widthClass = computed(() => (ui.sidebarCollapsed ? 'w-0' : 'w-60'))

// 新建标签状态
const showNewTag = ref(false)
const newTagName = ref('')
const newTagColor = ref(EVENT_COLORS[0])
const newTagInputRef = ref<HTMLInputElement | null>(null)

/** 点击日历日期 → 跳转该日日视图 */
function onDateSelect(d: import('dayjs').Dayjs) {
  ui.setDate(d)
  router.push(`/day/${d.format('YYYY-MM-DD')}`)
}

onMounted(() => {
  tags.fetchTags()
})

async function openNewTag() {
  showNewTag.value = true
  newTagName.value = ''
  newTagColor.value = EVENT_COLORS[0]
  await nextTick()
  newTagInputRef.value?.focus()
}

async function submitNewTag() {
  const name = newTagName.value.trim()
  if (!name)
    return
  await tags.createTag({ name, color: newTagColor.value })
  showNewTag.value = false
  newTagName.value = ''
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Enter') {
    e.preventDefault()
    submitNewTag()
  }
  else if (e.key === 'Escape') {
    showNewTag.value = false
  }
}
</script>

<template>
  <aside
    class="flex shrink-0 flex-col overflow-hidden border-r border-border bg-bg-secondary transition-[width] duration-200"
    :class="widthClass"
  >
    <div v-show="!ui.sidebarCollapsed" class="flex flex-1 flex-col overflow-hidden">
      <div class="flex flex-1 flex-col gap-4 overflow-y-auto p-3">
        <MiniCalendar :model-value="ui.currentDate" @update:model-value="onDateSelect" />

        <div>
          <div class="mb-2 flex items-center justify-between px-1">
            <p class="text-xs font-medium uppercase tracking-wide text-text-muted">
              标签
            </p>
            <button
              class="text-text-muted hover:text-text-primary"
              title="新建标签"
              @click="openNewTag"
            >
              +
            </button>
          </div>

          <!-- 新建标签输入 -->
          <div v-if="showNewTag" class="mb-2 rounded-md border border-border bg-bg-primary p-2">
            <input
              ref="newTagInputRef"
              v-model="newTagName"
              type="text"
              placeholder="标签名称"
              class="mb-2 w-full bg-transparent text-sm outline-none placeholder:text-text-muted"
              @keydown="onKeydown"
            >
            <div class="mb-2 flex flex-wrap gap-1.5">
              <button
                v-for="c in EVENT_COLORS"
                :key="c"
                class="h-4 w-4 rounded-full transition"
                :class="newTagColor === c ? 'ring-2 ring-offset-1 ring-offset-bg-primary ring-accent' : ''"
                :style="{ backgroundColor: c }"
                @click="newTagColor = c"
              />
            </div>
            <div class="flex justify-end gap-1">
              <button
                class="rounded px-2 py-0.5 text-xs text-text-muted hover:text-text-primary"
                @click="showNewTag = false"
              >
                取消
              </button>
              <button
                class="rounded bg-accent px-2 py-0.5 text-xs text-white hover:bg-accent-hover"
                @click="submitNewTag"
              >
                添加
              </button>
            </div>
          </div>

          <!-- 全部 -->
          <ul class="space-y-1">
            <li
              class="flex cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 text-sm transition"
              :class="tags.activeTagId === null
                ? 'bg-bg-tertiary text-text-primary'
                : 'text-text-secondary hover:bg-bg-tertiary hover:text-text-primary'"
              @click="tags.setActiveTag(null)"
            >
              <span class="h-2.5 w-2.5 rounded-full bg-text-muted" />
              全部
            </li>

            <li
              v-for="tag in tags.tags"
              :key="tag.id"
              class="group flex cursor-pointer items-center gap-2 rounded-md px-2 py-1.5 text-sm transition"
              :class="tags.activeTagId === tag.id
                ? 'bg-bg-tertiary text-text-primary'
                : 'text-text-secondary hover:bg-bg-tertiary hover:text-text-primary'"
              @click="tags.setActiveTag(tags.activeTagId === tag.id ? null : tag.id)"
            >
              <span
                class="h-2.5 w-2.5 rounded-full"
                :style="{ backgroundColor: tag.color }"
              />
              <span class="flex-1 truncate">{{ tag.name }}</span>
              <button
                class="text-text-muted opacity-0 transition hover:text-danger group-hover:opacity-100"
                title="删除标签"
                @click.stop="tags.deleteTag(tag.id)"
              >
                ×
              </button>
            </li>
          </ul>

          <p v-if="tags.tags.length === 0 && !showNewTag" class="px-2 py-1 text-xs text-text-muted">
            暂无标签，点上方 + 新建
          </p>
        </div>
      </div>
      <WeatherWidget />
    </div>
  </aside>
</template>
