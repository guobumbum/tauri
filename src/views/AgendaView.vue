<script setup lang="ts">
import type { EventInstance } from '@/types/event'
import { computed, onMounted, watch } from 'vue'
import ViewNav from '@/components/common/ViewNav.vue'
import { useEventsStore } from '@/stores/events'
import { useTagsStore } from '@/stores/tags'
import { useUiStore } from '@/stores/ui'
import { dayjs, now, toLocal, toUtcIso } from '@/utils/date'

const store = useEventsStore()
const ui = useUiStore()
const tags = useTagsStore()

/** 从今天起往后 30 天 */
const RANGE_DAYS = 30

const rangeLabel = computed(() => {
  const start = now().startOf('day')
  const end = start.add(RANGE_DAYS, 'day')
  return `${start.format('M月D日')} — ${end.format('M月D日')}（${RANGE_DAYS}天）`
})

/** 按日期分组的日程 */
const groupedByDate = computed(() => {
  const groups: { date: string, label: string, items: EventInstance[] }[] = []
  const map = new Map<string, EventInstance[]>()

  for (const ev of store.events) {
    const key = toLocal(ev.instanceStart).format('YYYY-MM-DD')
    if (!map.has(key))
      map.set(key, [])
    map.get(key)!.push(ev)
  }

  const sortedKeys = [...map.keys()].sort()
  for (const key of sortedKeys) {
    const items = map.get(key)!
    const d = dayjs(key)
    const today = now().startOf('day')
    let label: string
    if (d.isSame(today, 'day'))
      label = '今天'
    else if (d.isSame(today.add(1, 'day'), 'day'))
      label = '明天'
    else if (d.isSame(today.add(2, 'day'), 'day'))
      label = '后天'
    else
      label = d.format('M月D日 dddd')
    groups.push({ date: key, label, items })
  }

  return groups
})

async function load() {
  const start = now().startOf('day')
  const end = start.add(RANGE_DAYS, 'day')
  await store.fetchEvents(toUtcIso(start), toUtcIso(end), tags.activeTagId)
}

onMounted(load)
watch(() => tags.activeTagId, load)

function onEventClick(ev: EventInstance) {
  ui.openEventEditor(ev)
}

function formatTime(iso: string): string {
  return toLocal(iso).format('HH:mm')
}
</script>

<template>
  <section class="flex h-full flex-col p-4">
    <ViewNav
      title="议程"
      :subtitle="rangeLabel"
      :date="now()"
      @prev="() => {}"
      @next="() => {}"
      @today="load"
      @create="ui.openQuickCreate()"
    >
      <template #default />
    </ViewNav>

    <div class="flex-1 overflow-y-auto">
      <template v-if="store.loading">
        <p class="py-8 text-center text-text-secondary">
          加载中…
        </p>
      </template>
      <template v-else-if="groupedByDate.length === 0">
        <div class="flex h-full flex-col items-center justify-center text-center">
          <p class="text-lg text-text-secondary">
            未来 30 天没有日程
          </p>
          <p class="mt-2 text-sm text-text-muted">
            清空了，安心享受当下
          </p>
        </div>
      </template>
      <template v-else>
        <div
          v-for="group in groupedByDate"
          :key="group.date"
          class="mb-6"
        >
          <!-- 日期分组头 -->
          <div class="sticky top-0 z-10 mb-2 flex items-center gap-2 border-b border-border bg-bg-primary/90 py-1.5 backdrop-blur">
            <span class="text-sm font-medium">{{ group.label }}</span>
            <span class="text-xs text-text-muted">{{ group.items.length }} 项</span>
          </div>

          <!-- 日程列表 -->
          <ul class="space-y-1.5">
            <li
              v-for="item in group.items"
              :key="item.event.id + item.instanceStart"
              class="flex cursor-pointer items-center gap-3 rounded-lg border border-border bg-bg-secondary px-4 py-2.5 transition hover:border-accent/40"
              @click="onEventClick(item)"
            >
              <span
                class="h-3 w-3 shrink-0 rounded-full"
                :style="{ backgroundColor: item.event.color }"
              />
              <span class="w-16 shrink-0 text-sm text-text-secondary">
                {{ item.event.allDay ? '全天' : formatTime(item.instanceStart) }}
              </span>
              <span class="flex-1 truncate text-sm">{{ item.event.title }}</span>
              <span v-if="item.event.location" class="shrink-0 text-xs text-text-muted">{{ item.event.location }}</span>
              <span v-if="item.isRecurringInstance" class="shrink-0 text-xs text-accent" title="重复日程">↻</span>
            </li>
          </ul>
        </div>
      </template>
    </div>
  </section>
</template>
