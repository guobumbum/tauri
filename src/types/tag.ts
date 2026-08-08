/**
 * 标签前端类型 —— 对齐后端 models/tag.rs
 */

export interface Tag {
  id: string
  name: string
  color: string
}

export interface CreateTagDto {
  name: string
  color?: string
}

export type UpdateTagDto = Partial<CreateTagDto>
