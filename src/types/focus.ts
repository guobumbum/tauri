/**
 * 番茄专注前端类型 —— 对齐后端 models/focus.rs
 */

export interface FocusSession {
  id: string
  eventId: string | null
  startTime: string
  endTime: string | null
  durationMin: number | null
  completed: boolean
  /** 专注事项名称 */
  label: string
  createdAt: string
}

export interface StartFocusDto {
  eventId?: string | null
  durationMin: number
  label?: string
}

export interface FocusStats {
  todayMinutes: number
  todayCount: number
  totalMinutes: number
  totalCount: number
}

export interface LabelStat {
  label: string
  totalMinutes: number
  count: number
}

export interface DailyStat {
  date: string
  totalMinutes: number
  count: number
}
