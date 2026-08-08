/**
 * RRULE 前端工具 —— 生成常用重复规则字符串
 * 后端负责解析与展开，前端只负责选择与展示。
 */

export type RruleFreq = 'DAILY' | 'WEEKLY' | 'MONTHLY' | 'YEARLY'

export interface RrulePreset {
  label: string
  value: string | null
}

/** 预设重复规则（QuickCreate / EventForm 选择用） */
export const RRULE_PRESETS: RrulePreset[] = [
  { label: '不重复', value: null },
  { label: '每天', value: 'FREQ=DAILY' },
  { label: '每周', value: 'FREQ=WEEKLY' },
  { label: '每月', value: 'FREQ=MONTHLY' },
  { label: '每年', value: 'FREQ=YEARLY' },
  { label: '工作日', value: 'FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR' },
  { label: '隔周', value: 'FREQ=WEEKLY;INTERVAL=2' },
]

/** 人类可读描述 RRULE */
export function describeRrule(rrule: string | null): string {
  if (!rrule)
    return '不重复'
  const map: Record<string, string> = {
    'FREQ=DAILY': '每天',
    'FREQ=WEEKLY': '每周',
    'FREQ=MONTHLY': '每月',
    'FREQ=YEARLY': '每年',
    'FREQ=WEEKLY;BYDAY=MO,TU,WE,TH,FR': '工作日',
    'FREQ=WEEKLY;INTERVAL=2': '隔周',
  }
  if (map[rrule])
    return map[rrule]

  // 动态描述
  const parts = Object.fromEntries(
    rrule.split(';').map(p => p.split('=')),
  )
  const freq = parts.FREQ === 'DAILY' ? '每天' : parts.FREQ === 'WEEKLY' ? '每周' : parts.FREQ === 'MONTHLY' ? '每月' : '每年'
  const interval = parts.INTERVAL ? `/${parts.INTERVAL}` : ''
  return `${freq}${interval}`
}
