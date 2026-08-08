/**
 * 全局常量 —— 视图类型、默认颜色、提醒偏移预设等
 */

export type ViewType = 'today' | 'day' | 'week' | 'month' | 'agenda'

export const VIEW_TABS: { type: ViewType, label: string, path: string }[] = [
  { type: 'today', label: '今日', path: '/today' },
  { type: 'day', label: '日', path: '/day' },
  { type: 'week', label: '周', path: '/week' },
  { type: 'month', label: '月', path: '/month' },
  { type: 'agenda', label: '议程', path: '/agenda' },
]

/** 默认日程颜色（与技术设计 events.color 默认值一致） */
export const DEFAULT_EVENT_COLOR = '#4F8EF7'

/** 日程调色板（低饱和，配合极简风格） */
export const EVENT_COLORS = [
  '#4F8EF7',
  '#22C55E',
  '#F59E0B',
  '#EF4444',
  '#8B5CF6',
  '#14B8A6',
  '#EC4899',
  '#64748B',
]

/** 提前提醒偏移预设（分钟） */
export const REMINDER_OFFSETS = [0, 5, 15, 30, 60, 120, 1440]

/** 提醒轮询间隔（毫秒，后端调度器为 30 秒） */
export const REMINDER_POLL_INTERVAL = 30_000

/** 时间网格每小时高度（像素），用于日/周视图定位 */
export const HOUR_HEIGHT = 56

/** 一天小时数 */
export const HOURS_PER_DAY = 24
