import type { AppEvent, CreateEventDto, EventInstance, UpdateEventDto } from '@/types/event'
/**
 * 日程 Store —— 唯一日程数据来源
 * 组件通过 store 读写数据，store 通过 useTauri 调后端。
 * (数据流：组件 -> store -> invoke -> Rust command -> service -> db)
 */
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke, isTauri } from '@/composables/useTauri'

export const useEventsStore = defineStore('events', () => {
  const events = ref<EventInstance[]>([])
  const loading = ref(false)
  const range = ref<{ start: string, end: string } | null>(null)

  /** 查询时间范围内的日程（含重复展开，由后端完成） */
  async function fetchEvents(start: string, end: string, tagId?: string | null) {
    if (!isTauri()) {
      events.value = []
      return
    }
    loading.value = true
    try {
      events.value = await invoke<EventInstance[]>('get_events_in_range', {
        start,
        end,
        tagId: tagId ?? undefined,
      })
      range.value = { start, end }
    }
    catch (e) {
      console.error('[events] fetchEvents 失败:', e)
    }
    finally {
      loading.value = false
    }
  }

  /** 用上次 range 重新拉取（增删改后刷新视图） */
  async function refetch() {
    if (range.value) {
      await fetchEvents(range.value.start, range.value.end)
    }
  }

  async function createEvent(dto: CreateEventDto): Promise<AppEvent | null> {
    if (!isTauri())
      return null
    try {
      const ev = await invoke<AppEvent>('create_event', { payload: dto })
      await refetch()
      return ev
    }
    catch (e) {
      console.error('[events] createEvent 失败:', e)
      return null
    }
  }

  async function updateEvent(id: string, dto: UpdateEventDto): Promise<AppEvent | null> {
    if (!isTauri())
      return null
    try {
      const ev = await invoke<AppEvent>('update_event', { id, payload: dto })
      await refetch()
      return ev
    }
    catch (e) {
      console.error('[events] updateEvent 失败:', e)
      return null
    }
  }

  /** 软删除（技术设计：deleted_at，支持撤销） */
  async function deleteEvent(id: string): Promise<boolean> {
    if (!isTauri())
      return false
    try {
      await invoke('delete_event', { id })
      // 乐观移除，撤销时 refetch 恢复
      events.value = events.value.filter(e => e.event.id !== id)
      return true
    }
    catch (e) {
      console.error('[events] deleteEvent 失败:', e)
      return false
    }
  }

  /** 恢复软删除（撤销删除） */
  async function restoreEvent(id: string): Promise<boolean> {
    if (!isTauri())
      return false
    try {
      await invoke('restore_event', { id })
      await refetch()
      return true
    }
    catch (e) {
      console.error('[events] restoreEvent 失败:', e)
      return false
    }
  }

  return {
    events,
    loading,
    range,
    fetchEvents,
    refetch,
    createEvent,
    updateEvent,
    deleteEvent,
    restoreEvent,
  }
})
