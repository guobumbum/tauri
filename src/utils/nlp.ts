/**
 * 自然语言时间解析 —— 本地规则引擎（不联网，不接大模型）
 * 解析中文时间表达，如"明天下午3点开会"、"下周一上午10点周会"
 * 返回解析出的时间 + 剩余标题
 */
import { dayjs, type Dayjs } from '@/utils/date'

export interface ParsedInput {
  /** 解析出的开始时间（本地） */
  startTime: Dayjs | null
  /** 解析出的时长（分钟），null=默认1小时 */
  durationMin: number | null
  /** 剩余的标题文本 */
  title: string
  /** 是否全天事件 */
  allDay: boolean
}

/** 解析自然语言输入 */
export function parseNaturalLanguage(input: string): ParsedInput {
  let text = input.trim()
  let startTime: Dayjs | null = null
  let durationMin: number | null = null
  let allDay = false
  const now = dayjs()

  // === 日期关键词 ===
  // "后天"
  let dayOffset = 0
  if (text.startsWith('后天') || /\s后天/.test(text)) {
    dayOffset = 2
    text = text.replace(/^后天\s*/, '').replace(/\s*后天\s*/, ' ')
  }
  else if (text.startsWith('明天') || /\s明天/.test(text)) {
    dayOffset = 1
    text = text.replace(/^明天\s*/, '').replace(/\s*明天\s*/, ' ')
  }
  else if (text.startsWith('今天') || /\s今天/.test(text)) {
    dayOffset = 0
    text = text.replace(/^今天\s*/, '').replace(/\s*今天\s*/, ' ')
  }
  // "下周一" ~ "下周日"
  else if (/下周[一二三四五六日天]/.test(text)) {
    const m = text.match(/下周([一二三四五六日天])/)
    if (m) {
      const dowMap: Record<string, number> = { 一: 1, 二: 2, 三: 3, 四: 4, 五: 5, 六: 6, 日: 0, 天: 0 }
      const targetDow = dowMap[m[1]] ?? 1
      const nextWeek = now.add(7, 'day')
      let d = nextWeek.day(targetDow)
      if (d.isBefore(nextWeek.startOf('day')))
        d = d.add(7, 'day')
      startTime = d
      text = text.replace(/下周[一二三四五六日天]\s*/, '')
    }
  }
  // "周一" ~ "周日"（本周或下周最近的）
  else if (/(?:^|\s)周[一二三四五六日天]/.test(text)) {
    const m = text.match(/周([一二三四五六日天])/)
    if (m) {
      const dowMap: Record<string, number> = { 一: 1, 二: 2, 三: 3, 四: 4, 五: 5, 六: 6, 日: 0, 天: 0 }
      const targetDow = dowMap[m[1]] ?? 1
      let d = now.day(targetDow)
      if (d.isBefore(now.startOf('day')))
        d = d.add(7, 'day')
      startTime = d
      text = text.replace(/周[一二三四五六日天]\s*/, '')
    }
  }

  if (dayOffset > 0 && !startTime) {
    startTime = now.add(dayOffset, 'day')
  }

  // === 时间表达 ===
  // "下午3点" / "下午3点半" / "下午3:30"
  const pmMatch = text.match(/下午(\d{1,2})(?::(\d{2}))?(?:点半)?/)
  const amMatch = text.match(/上午(\d{1,2})(?::(\d{2}))?(?:点半)?/)
  const timeMatch = text.match(/(\d{1,2})[:：点](\d{2})?分?(?:点半)?/)

  let hour: number | null = null
  let minute = 0

  if (pmMatch) {
    hour = Number.parseInt(pmMatch[1]) + 12
    if (hour >= 24)
      hour -= 12 // "下午12点" = 12点
    minute = pmMatch[2] ? Number.parseInt(pmMatch[2]) : (pmMatch[0].includes('点半') ? 30 : 0)
    text = text.replace(pmMatch[0], '')
  }
  else if (amMatch) {
    hour = Number.parseInt(amMatch[1])
    if (hour === 12)
      hour = 0 // "上午12点" = 0点
    minute = amMatch[2] ? Number.parseInt(amMatch[2]) : (amMatch[0].includes('点半') ? 30 : 0)
    text = text.replace(amMatch[0], '')
  }
  else if (timeMatch) {
    hour = Number.parseInt(timeMatch[1])
    minute = timeMatch[2] ? Number.parseInt(timeMatch[2]) : (timeMatch[0].includes('点半') ? 30 : 0)
    text = text.replace(timeMatch[0], '')
  }

  // "全天"
  if (/全天/.test(text)) {
    allDay = true
    text = text.replace(/全天\s*/, '')
  }

  // 组合日期 + 时间
  if (startTime && hour !== null) {
    startTime = startTime.hour(hour).minute(minute).second(0)
  }
  else if (!startTime && hour !== null) {
    // 只有时间，没有日期 → 今天（若已过则明天）
    startTime = now.hour(hour).minute(minute).second(0)
    if (startTime.isBefore(now))
      startTime = startTime.add(1, 'day')
  }
  else if (startTime && hour === null && !allDay) {
    // 只有日期没有时间 → 全天
    allDay = true
  }

  // === 时长表达 ===
  const durMatch = text.match(/(\d+)\s*(小时|分钟|分)/)
  if (durMatch) {
    const n = Number.parseInt(durMatch[1])
    durationMin = durMatch[2].includes('小时') ? n * 60 : n
    text = text.replace(durMatch[0], '')
  }

  // 清理标题
  text = text.replace(/\s+/g, ' ').trim()

  return { startTime, durationMin, title: text || input, allDay }
}
