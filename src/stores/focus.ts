/**
 * 番茄专注 Store —— 计时器状态 + 后端会话记录 + 统计
 */
import type { DailyStat, FocusStats, LabelStat, StartFocusDto } from '@/types/focus'
import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { invoke, isTauri } from '@/composables/useTauri'

/** 默认番茄时长（分钟） */
const DEFAULT_DURATION = 25

export const useFocusStore = defineStore('focus', () => {
  const running = ref(false)
  const sessionId = ref<string | null>(null)
  const durationMin = ref(DEFAULT_DURATION)
  const label = ref('')
  const remainingSec = ref(0)
  const stats = ref<FocusStats>({ todayMinutes: 0, todayCount: 0, totalMinutes: 0, totalCount: 0 })
  const labelStats = ref<LabelStat[]>([])
  const dailyStats = ref<DailyStat[]>([])

  let timer: ReturnType<typeof setInterval> | null = null

  const progress = computed(() => {
    if (durationMin.value === 0)
      return 0
    return 1 - remainingSec.value / (durationMin.value * 60)
  })

  const remainingLabel = computed(() => {
    const m = Math.floor(remainingSec.value / 60)
    const s = remainingSec.value % 60
    return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
  })

  async function start(durationMinArg?: number, labelArg?: string) {
    if (running.value)
      return
    const dur = durationMinArg ?? DEFAULT_DURATION
    if (!isTauri()) {
      running.value = true
      durationMin.value = dur
      remainingSec.value = dur * 60
      startTimer()
      return
    }
    try {
      const dto: StartFocusDto = { durationMin: dur, label: labelArg || undefined }
      const session = await invoke<{ id: string }>('start_focus', { payload: dto })
      sessionId.value = session.id
      running.value = true
      durationMin.value = dur
      remainingSec.value = dur * 60
      startTimer()
    }
    catch (e) {
      console.error('[focus] start 失败:', e)
    }
  }

  function startTimer() {
    timer = setInterval(() => {
      if (remainingSec.value > 0) {
        remainingSec.value--
      }
      else {
        complete(true)
      }
    }, 1000)
  }

  async function stop() {
    if (!running.value)
      return
    if (timer) {
      clearInterval(timer)
      timer = null
    }
    running.value = false
    if (isTauri() && sessionId.value) {
      try {
        await invoke('end_focus', { id: sessionId.value, completed: false })
      }
      catch (e) {
        console.error('[focus] stop 失败:', e)
      }
    }
    sessionId.value = null
    remainingSec.value = 0
  }

  async function complete(completed: boolean) {
    if (timer) {
      clearInterval(timer)
      timer = null
    }
    running.value = false
    if (isTauri() && sessionId.value) {
      try {
        await invoke('end_focus', { id: sessionId.value, completed })
        await fetchStats()
      }
      catch (e) {
        console.error('[focus] complete 失败:', e)
      }
    }
    sessionId.value = null
    remainingSec.value = 0
  }

  async function fetchStats() {
    if (!isTauri())
      return
    try {
      stats.value = await invoke<FocusStats>('get_focus_stats')
    }
    catch (e) {
      console.error('[focus] fetchStats 失败:', e)
    }
  }

  async function fetchReportStats(days = 30) {
    if (!isTauri())
      return
    try {
      const [labels, daily] = await Promise.all([
        invoke<LabelStat[]>('get_label_stats', { days }),
        invoke<DailyStat[]>('get_daily_stats', { days }),
      ])
      labelStats.value = labels
      dailyStats.value = daily
    }
    catch (e) {
      console.error('[focus] fetchReportStats 失败:', e)
    }
  }

  return {
    running,
    sessionId,
    durationMin,
    label,
    remainingSec,
    stats,
    labelStats,
    dailyStats,
    progress,
    remainingLabel,
    start,
    stop,
    complete,
    fetchStats,
    fetchReportStats,
  }
})
