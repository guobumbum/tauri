import type { EventInstance } from '@/types/event'
import type { ViewType } from '@/utils/constants'
/**
 * UI Store —— 视图状态：当前视图、选中日期、侧栏、Toast、弹窗
 */
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { dayjs, type Dayjs } from '@/utils/date'

export interface ToastItem {
  id: number
  message: string
  type: 'info' | 'success' | 'error'
  duration: number
  /** 可选撤销回调（如删除撤销） */
  undo?: () => void
}

let toastId = 0

export const useUiStore = defineStore('ui', () => {
  const currentView = ref<ViewType>('today')
  const currentDate = ref<Dayjs>(dayjs())
  const sidebarCollapsed = ref(false)
  const toasts = ref<ToastItem[]>([])

  // 弹窗状态
  const quickCreateOpen = ref(false)
  /** 正在编辑/查看的日程实例；null 表示关闭 */
  const editingEvent = ref<EventInstance | null>(null)

  function setView(view: ViewType) {
    currentView.value = view
  }

  function setDate(date: Dayjs) {
    currentDate.value = date
  }

  function goToday() {
    currentDate.value = dayjs()
  }

  function toggleSidebar() {
    sidebarCollapsed.value = !sidebarCollapsed.value
  }

  function openQuickCreate() {
    quickCreateOpen.value = true
  }

  function closeQuickCreate() {
    quickCreateOpen.value = false
  }

  function openEventEditor(event: EventInstance) {
    editingEvent.value = event
  }

  function closeEventEditor() {
    editingEvent.value = null
  }

  function addToast(
    message: string,
    type: ToastItem['type'] = 'info',
    duration = 3000,
    undo?: () => void,
  ) {
    const id = ++toastId
    toasts.value.push({ id, message, type, duration, undo })
    if (duration > 0) {
      setTimeout(() => removeToast(id), duration)
    }
    return id
  }

  function removeToast(id: number) {
    toasts.value = toasts.value.filter(t => t.id !== id)
  }

  return {
    currentView,
    currentDate,
    sidebarCollapsed,
    toasts,
    quickCreateOpen,
    editingEvent,
    setView,
    setDate,
    goToday,
    toggleSidebar,
    openQuickCreate,
    closeQuickCreate,
    openEventEditor,
    closeEventEditor,
    addToast,
    removeToast,
  }
})
