<script setup lang="ts">
import type { AppEvent } from '@/types/event'
import { computed, ref, watch } from 'vue'
import { useSearchStore } from '@/stores/search'
import { useUiStore } from '@/stores/ui'
import { formatDateTime, toLocal } from '@/utils/date'

const search = useSearchStore()
const ui = useUiStore()

const inputRef = ref<HTMLInputElement | null>(null)

// 打开时自动聚焦 + 防抖搜索
watch(
  () => search.open,
  (open) => {
    if (open) {
      setTimeout(() => inputRef.value?.focus(), 50)
    }
  },
)

let timer: ReturnType<typeof setTimeout> | null = null
watch(
  () => search.query,
  (q) => {
    if (timer)
      clearTimeout(timer)
    if (!q.trim()) {
      search.results = []
      return
    }
    timer = setTimeout(() => search.search(), 250)
  },
)

const groupedByDate = computed(() => {
  const groups: { date: string, items: AppEvent[] }[] = []
  const map = new Map<string, AppEvent[]>()
  for (const ev of search.results) {
    const key = toLocal(ev.startTime).format('YYYY-MM-DD')
    if (!map.has(key))
      map.set(key, [])
    map.get(key)!.push(ev)
  }
  for (const [date, items] of map) {
    groups.push({ date, items })
  }
  return groups
})

function onResultClick(ev: AppEvent) {
  // 跳转到该日程所在日的日视图
  const d = toLocal(ev.startTime).format('YYYY-MM-DD')
  search.closeSearch()
  ui.addToast(`跳转到 ${d}`, 'info', 1500)
  window.location.hash = `#/day/${d}`
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Escape')
    search.closeSearch()
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="search.open"
      class="fixed inset-0 z-50 flex items-start justify-center bg-black/30 pt-20"
      @click.self="search.closeSearch()"
      @keydown="onKeydown"
    >
      <div class="w-full max-w-xl rounded-xl border border-border bg-bg-primary shadow-2xl">
        <!-- 搜索输入 -->
        <div class="flex items-center gap-2 border-b border-border px-4 py-3">
          <span class="text-text-muted">🔍</span>
          <input
            ref="inputRef"
            :value="search.query"
            type="text"
            placeholder="搜索日程（标题、备注、分类）…"
            class="flex-1 bg-transparent text-sm outline-none placeholder:text-text-muted"
            @input="search.setQuery(($event.target as HTMLInputElement).value)"
          >
          <button
            class="text-xs text-text-muted hover:text-text-primary"
            @click="search.closeSearch()"
          >
            Esc
          </button>
        </div>

        <!-- 结果列表 -->
        <div class="max-h-96 overflow-y-auto p-2">
          <template v-if="search.loading">
            <p class="px-3 py-4 text-center text-sm text-text-muted">
              搜索中…
            </p>
          </template>
          <template v-else-if="search.results.length === 0 && search.query.trim()">
            <p class="px-3 py-4 text-center text-sm text-text-muted">
              没有匹配的日程
            </p>
          </template>
          <template v-else-if="search.results.length === 0">
            <p class="px-3 py-4 text-center text-sm text-text-muted">
              输入关键词搜索日程标题、备注、分类
            </p>
          </template>
          <template v-else>
            <div
              v-for="group in groupedByDate"
              :key="group.date"
              class="mb-2"
            >
              <p class="px-3 py-1 text-xs font-medium text-text-muted">
                {{ toLocal(group.items[0].startTime).format('M月D日 dddd') }}
              </p>
              <button
                v-for="ev in group.items"
                :key="ev.id"
                class="flex w-full items-center gap-3 rounded-lg px-3 py-2 text-left transition hover:bg-bg-secondary"
                @click="onResultClick(ev)"
              >
                <span
                  class="h-2.5 w-2.5 shrink-0 rounded-full"
                  :style="{ backgroundColor: ev.color }"
                />
                <div class="flex-1 overflow-hidden">
                  <p class="truncate text-sm">
                    {{ ev.title }}
                  </p>
                  <p class="text-xs text-text-muted">
                    {{ formatDateTime(ev.startTime) }}
                    <span v-if="ev.location"> · {{ ev.location }}</span>
                  </p>
                </div>
                <span v-if="ev.category" class="shrink-0 text-xs text-text-muted">{{ ev.category }}</span>
              </button>
            </div>
          </template>
        </div>
      </div>
    </div>
  </Teleport>
</template>
