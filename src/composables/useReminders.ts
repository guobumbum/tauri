import type { ReminderWithEvent } from '@/types/reminder'
/**
 * 提醒组合式函数 —— 监听后端 reminder-fired 事件 + dismiss/snooze 操作
 * "关了窗也不能漏提醒"：托盘进程存活时后端持续触发，前端打开后接收事件弹应用内提醒。
 */
import { ref } from 'vue'
import { invoke, isTauri, on } from '@/composables/useTauri'
import { useUiStore } from '@/stores/ui'

/** 当前活跃的提醒队列（未 dismiss/snooze 的） */
const activeReminders = ref<ReminderWithEvent[]>([])

let listening = false

export function useReminders() {
  const ui = useUiStore()

  /** 启动监听（App 挂载时调用一次） */
  async function startListening() {
    if (listening || !isTauri())
      return
    listening = true

    await on<ReminderWithEvent>('reminder-fired', (payload) => {
      activeReminders.value.push(payload)
      ui.addToast(`提醒：${payload.eventTitle}`, 'info', 0)
    })
  }

  /** 查询未来待触发的提醒（状态栏"下一个提醒"用） */
  async function fetchUpcoming(limit = 5): Promise<ReminderWithEvent[]> {
    if (!isTauri())
      return []
    try {
      return await invoke<ReminderWithEvent[]>('get_pending_reminders', { limit })
    }
    catch (e) {
      console.error('[reminders] fetchUpcoming 失败:', e)
      return []
    }
  }

  async function dismiss(id: string) {
    if (!isTauri())
      return
    try {
      await invoke('dismiss_reminder', { id })
      activeReminders.value = activeReminders.value.filter(r => r.id !== id)
    }
    catch (e) {
      console.error('[reminders] dismiss 失败:', e)
    }
  }

  async function snooze(id: string, delayMin: number) {
    if (!isTauri())
      return
    try {
      await invoke('snooze_reminder', { id, delayMin })
      activeReminders.value = activeReminders.value.filter(r => r.id !== id)
      ui.addToast(`${delayMin} 分钟后再次提醒`, 'info')
    }
    catch (e) {
      console.error('[reminders] snooze 失败:', e)
    }
  }

  return {
    activeReminders,
    startListening,
    fetchUpcoming,
    dismiss,
    snooze,
  }
}
