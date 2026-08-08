/**
 * 子任务 Store —— 日程下的清单项
 */
import type { ChecklistItem, CreateChecklistDto, UpdateChecklistDto } from '@/types/checklist'
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke, isTauri } from '@/composables/useTauri'

export const useChecklistStore = defineStore('checklist', () => {
  const items = ref<ChecklistItem[]>([])
  const loading = ref(false)
  const currentEventId = ref<string | null>(null)

  async function fetchItems(eventId: string) {
    if (!isTauri()) {
      items.value = []
      return
    }
    loading.value = true
    currentEventId.value = eventId
    try {
      items.value = await invoke<ChecklistItem[]>('list_checklist', { eventId })
    }
    catch (e) {
      console.error('[checklist] fetchItems 失败:', e)
    }
    finally {
      loading.value = false
    }
  }

  async function create(content: string): Promise<ChecklistItem | null> {
    if (!isTauri() || !currentEventId.value)
      return null
    try {
      const item = await invoke<ChecklistItem>('create_checklist', {
        payload: { eventId: currentEventId.value, content } satisfies CreateChecklistDto,
      })
      items.value.push(item)
      return item
    }
    catch (e) {
      console.error('[checklist] create 失败:', e)
      return null
    }
  }

  async function toggle(id: string) {
    if (!isTauri())
      return
    // 乐观切换
    const idx = items.value.findIndex(i => i.id === id)
    if (idx >= 0)
      items.value[idx].completed = !items.value[idx].completed
    try {
      await invoke('toggle_checklist', { id })
    }
    catch (e) {
      // 回滚
      if (idx >= 0)
        items.value[idx].completed = !items.value[idx].completed
      console.error('[checklist] toggle 失败:', e)
    }
  }

  async function update(id: string, dto: UpdateChecklistDto) {
    if (!isTauri())
      return
    try {
      const updated = await invoke<ChecklistItem>('update_checklist', { id, payload: dto })
      const idx = items.value.findIndex(i => i.id === id)
      if (idx >= 0)
        items.value[idx] = updated
    }
    catch (e) {
      console.error('[checklist] update 失败:', e)
    }
  }

  async function remove(id: string) {
    if (!isTauri())
      return
    try {
      await invoke('delete_checklist', { id })
      items.value = items.value.filter(i => i.id !== id)
    }
    catch (e) {
      console.error('[checklist] remove 失败:', e)
    }
  }

  function clear() {
    items.value = []
    currentEventId.value = null
  }

  return { items, loading, currentEventId, fetchItems, create, toggle, update, remove, clear }
})
