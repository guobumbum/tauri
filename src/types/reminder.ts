/**
 * 提醒相关前端类型 —— 对齐后端 models/reminder.rs
 */

/** 提醒 + 关联日程信息（后端 join 查询结果） */
export interface ReminderWithEvent {
  id: string
  eventId: string
  /** 实际触发时间 ISO 8601 UTC */
  triggerAt: string
  /** 提前分钟数 */
  offsetMin: number
  fired: boolean
  /** 关联日程标题 */
  eventTitle: string
  /** 关联日程颜色 */
  eventColor: string
  /** 关联日程开始时间 ISO 8601 UTC */
  eventStart: string
}
