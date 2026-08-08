import type { CreateEventDto, UpdateEventDto } from '@/types/event'
/**
 * 日程操作组合式函数 —— 供组件使用，封装 store + 错误提示 + 撤销
 */
import { useEventsStore } from '@/stores/events'
import { useUiStore } from '@/stores/ui'

export function useEvents() {
  const store = useEventsStore()
  const ui = useUiStore()

  async function create(dto: CreateEventDto) {
    const ev = await store.createEvent(dto)
    if (ev)
      ui.addToast('已创建日程', 'success')
    else
      ui.addToast('创建失败', 'error')
    return ev
  }

  async function update(id: string, dto: UpdateEventDto) {
    const ev = await store.updateEvent(id, dto)
    if (ev)
      ui.addToast('已更新', 'success')
    else
      ui.addToast('更新失败', 'error')
    return ev
  }

  /** 拖拽更新（静默成功，失败提示） */
  async function updateByDrag(id: string, dto: UpdateEventDto) {
    const ev = await store.updateEvent(id, dto)
    if (!ev)
      ui.addToast('拖拽更新失败', 'error')
    return ev
  }

  /** 软删除，Toast 带撤销（6 秒内可恢复） */
  async function remove(id: string) {
    const ok = await store.deleteEvent(id)
    if (ok) {
      ui.addToast('已删除', 'info', 6000, async () => {
        const restored = await store.restoreEvent(id)
        if (restored)
          ui.addToast('已恢复', 'success')
        else
          ui.addToast('恢复失败', 'error')
      })
    }
    else {
      ui.addToast('删除失败', 'error')
    }
    return ok
  }

  return { ...store, create, update, updateByDrag, remove }
}
