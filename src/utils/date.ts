/**
 * 日期工具 —— 基于 dayjs，封装 UTC <-> 本地时区转换与格式化
 * 技术设计铁律：时间一律 UTC 存储、本地展示。
 */
import dayjs, { type Dayjs } from 'dayjs'
import isoWeek from 'dayjs/plugin/isoWeek'
import localizedFormat from 'dayjs/plugin/localizedFormat'
import utc from 'dayjs/plugin/utc'
import 'dayjs/locale/zh-cn'

dayjs.extend(utc)
dayjs.extend(isoWeek)
dayjs.extend(localizedFormat)
dayjs.locale('zh-cn')

/** 将 UTC ISO 字符串转为本地 Dayjs */
export function toLocal(iso: string): Dayjs {
  return dayjs.utc(iso).local()
}

/** 当前本地时间 */
export function now(): Dayjs {
  return dayjs()
}

/** 转 UTC ISO 字符串（用于写回后端存储） */
export function toUtcIso(d: Dayjs): string {
  return d.utc().toISOString()
}

/** Dayjs 转 datetime-local input 所需格式（本地时间 YYYY-MM-DDTHH:mm） */
export function toLocalInput(d: Dayjs): string {
  return d.format('YYYY-MM-DDTHH:mm')
}

/** 本地展示格式化：月日 */
export function formatDate(iso: string): string {
  return toLocal(iso).format('M月D日')
}

/** 本地展示格式化：时分（24/12 小时制） */
export function formatTime(iso: string, hour12 = false): string {
  return toLocal(iso).format(hour12 ? 'h:mm A' : 'HH:mm')
}

/** 本地展示格式化：完整日期时间 */
export function formatDateTime(iso: string, hour12 = false): string {
  return `${formatDate(iso)} ${formatTime(iso, hour12)}`
}

/** 获取某天所在周的起始（按周起始日） */
export function startOfWeek(date: Dayjs, weekStart: 0 | 1 = 1): Dayjs {
  // weekStart=1 周一为首；=0 周日为首
  const day = date.day() // 0=周日 ... 6=周六
  const diff = weekStart === 1 ? (day === 0 ? 6 : day - 1) : day
  return date.subtract(diff, 'day').startOf('day')
}

/** 获取某天所在周的结束 */
export function endOfWeek(date: Dayjs, weekStart: 0 | 1 = 1): Dayjs {
  return startOfWeek(date, weekStart).add(6, 'day').endOf('day')
}

/** 判断两个日期是否同一天（本地） */
export function isSameDay(a: Dayjs, b: Dayjs): boolean {
  return a.format('YYYY-MM-DD') === b.format('YYYY-MM-DD')
}

/** 是否为今天 */
export function isToday(date: Dayjs): boolean {
  return isSameDay(date, now())
}

/** 生成日期区间数组 [start, start+1, ..., end] */
export function eachDay(start: Dayjs, end: Dayjs): Dayjs[] {
  const days: Dayjs[] = []
  let cur = start.startOf('day')
  const last = end.startOf('day')
  while (cur.isBefore(last) || cur.isSame(last)) {
    days.push(cur)
    cur = cur.add(1, 'day')
  }
  return days
}

export { dayjs }
export type { Dayjs }
