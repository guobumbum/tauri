<script setup lang="ts">
import type { EventInstance } from '@/types/event'
import { computed, onMounted, watch } from 'vue'
import { useEventsStore } from '@/stores/events'
import { useTagsStore } from '@/stores/tags'
import { useUiStore } from '@/stores/ui'
import { formatTime, now, toUtcIso } from '@/utils/date'

const store = useEventsStore()
const ui = useUiStore()
const tags = useTagsStore()

const todayLabel = computed(() => now().format('M月D日 dddd'))

function refetch() {
  const start = now().startOf('day')
  const end = start.add(1, 'day')
  store.fetchEvents(toUtcIso(start), toUtcIso(end), tags.activeTagId)
}

onMounted(refetch)
watch(() => tags.activeTagId, refetch)

function onCreate() {
  ui.openQuickCreate()
}

function openEvent(item: EventInstance) {
  ui.openEventEditor(item)
}
</script>

<template>
  <section class="flex h-full flex-col p-6">
    <header class="mb-6 flex items-center justify-between">
      <div>
        <h1 class="text-2xl font-semibold">
          今日
        </h1>
        <p class="mt-1 text-sm text-text-secondary">
          {{ todayLabel }}
        </p>
      </div>
      <button
        class="rounded-lg bg-accent px-4 py-2 text-sm font-medium text-white transition hover:bg-accent-hover"
        @click="onCreate"
      >
        + 新建日程
      </button>
    </header>

    <div class="flex-1 overflow-y-auto">
      <template v-if="store.loading">
        <p class="text-text-secondary">
          加载中…
        </p>
      </template>
      <template v-else-if="store.events.length">
        <ul class="space-y-2">
          <li
            v-for="item in store.events"
            :key="item.event.id + item.instanceStart"
            class="flex cursor-pointer items-center gap-3 rounded-lg border border-border bg-bg-secondary px-4 py-3 transition hover:border-accent"
            @click="openEvent(item)"
          >
            <span
              class="h-3 w-3 shrink-0 rounded-full"
              :style="{ backgroundColor: item.event.color }"
            />
            <span class="w-20 shrink-0 text-sm text-text-secondary">
              {{ item.event.allDay ? '全天' : formatTime(item.instanceStart) }}
            </span>
            <span class="flex-1 truncate">{{ item.event.title }}</span>
            <span v-if="item.event.location" class="text-xs text-text-muted">{{ item.event.location }}</span>
          </li>
        </ul>
      </template>
      <template v-else>
        <div class="flex h-full flex-col items-center justify-center text-center">
          <p class="text-lg text-text-secondary">
            今天还没有安排
          </p>
          <p class="mt-2 text-sm text-text-muted">
            专注于当下，或点上方“新建日程”记一笔
          </p>
          <button
            class="mt-4 rounded-md bg-accent px-4 py-2 text-sm font-medium text-white transition hover:bg-accent-hover"
            @click="onCreate"
          >
            + 新建日程
          </button>
        </div>
      </template>
    </div>
  </section>
</template>
