/**
 * 待办前端类型 —— 对齐后端 models/todo.rs
 */

export type Priority = 0 | 1 | 2 | 3

export interface Todo {
  id: string
  title: string
  description: string
  /** 0=无, 1=低, 2=中, 3=高 */
  priority: Priority
  completed: boolean
  completedAt: string | null
  /** ISO 8601 UTC，可选截止日期 */
  dueDate: string | null
  category: string
  sortOrder: number
  createdAt: string
  updatedAt: string
}

export interface CreateTodoDto {
  title: string
  description?: string
  priority?: Priority
  dueDate?: string | null
  category?: string
}

export type UpdateTodoDto = Partial<CreateTodoDto>

export interface TodoFilter {
  /** null=全部, true=已完成, false=未完成 */
  completed?: boolean | null
  category?: string | null
}

export const PRIORITY_LABELS: Record<Priority, string> = {
  0: '无',
  1: '低',
  2: '中',
  3: '高',
}

export const PRIORITY_COLORS: Record<Priority, string> = {
  0: '#9CA3AF',
  1: '#22C55E',
  2: '#F59E0B',
  3: '#EF4444',
}
