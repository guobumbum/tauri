/**
 * 子任务前端类型 —— 对齐后端 models/checklist.rs
 */

export interface ChecklistItem {
  id: string
  eventId: string
  content: string
  completed: boolean
  sortOrder: number
  createdAt: string
}

export interface CreateChecklistDto {
  eventId: string
  content: string
}

export interface UpdateChecklistDto {
  content?: string
  completed?: boolean
  sortOrder?: number
}
