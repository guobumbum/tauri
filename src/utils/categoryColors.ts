/**
 * 分类颜色规则 —— 分类名 → 颜色映射
 * 存在 localStorage（MVP 简化，不进后端 settings 表）
 * QuickCreate/EventForm 新建时自动应用
 */
import { EVENT_COLORS } from '@/utils/constants'

const STORAGE_KEY = 'richeng:category-colors'

/** 读取分类颜色映射 */
export function loadCategoryColors(): Record<string, string> {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (raw)
      return JSON.parse(raw) as Record<string, string>
  }
  catch {
    // 损坏数据回退空
  }
  return {}
}

/** 保存分类颜色映射 */
export function saveCategoryColors(map: Record<string, string>) {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(map))
}

/** 设置某分类的颜色 */
export function setCategoryColor(category: string, color: string) {
  const map = loadCategoryColors()
  if (category.trim()) {
    map[category.trim()] = color
    saveCategoryColors(map)
  }
}

/** 删除某分类的颜色规则 */
export function removeCategoryColor(category: string) {
  const map = loadCategoryColors()
  delete map[category]
  saveCategoryColors(map)
}

/** 根据分类名查颜色，未配置返回 null */
export function getColorForCategory(category: string): string | null {
  if (!category.trim())
    return null
  const map = loadCategoryColors()
  return map[category.trim()] ?? null
}

/** 根据分类名自动分配一个颜色（哈希取模） */
export function autoAssignColor(category: string): string {
  let hash = 0
  for (const c of category)
    hash = (hash * 31 + c.codePointAt(0)!) % EVENT_COLORS.length
  return EVENT_COLORS[hash % EVENT_COLORS.length]
}
