/**
 * 日程相关前端类型 —— 对齐后端 models/event.rs (技术设计 6.3)
 * 时间一律 ISO 8601 UTC 字符串，展示时转本地时区。
 */

/** 日程事件（母事件） */
export interface AppEvent {
  id: string
  title: string
  description: string
  location: string
  /** ISO 8601 UTC */
  startTime: string
  /** ISO 8601 UTC，null 表示无结束 */
  endTime: string | null
  allDay: boolean
  color: string
  category: string
  /** RRULE 字符串 (RFC 5545)，null 表示非重复 */
  rrule: string | null
  rruleUntil: string | null
  /** 排除日期列表（ISO 8601 UTC），单实例修改时排除母事件该日期 */
  exdates: string[]
  /** 重复实例编辑时指向母事件 */
  parentId: string | null
  createdAt: string
  updatedAt: string
}

/** 重复日程展开后的具体实例 */
export interface EventInstance {
  /** 实例所属母事件数据 */
  event: AppEvent
  /** 该实例的实际开始时间 ISO 8601 UTC */
  instanceStart: string
  instanceEnd: string | null
  isRecurringInstance: boolean
}

/** 创建日程入参 */
export interface CreateEventDto {
  title: string
  description?: string
  location?: string
  /** ISO 8601 UTC */
  startTime: string
  endTime?: string | null
  allDay?: boolean
  color?: string
  category?: string
  rrule?: string | null
  /** 提前提醒分钟数列表 */
  reminders?: number[]
}

/** 更新日程入参（部分字段） */
export type UpdateEventDto = Partial<CreateEventDto>
