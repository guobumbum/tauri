/**
 * 应用设置类型 —— 对应 settings 表 KV 存储
 */

export type ThemeMode = 'light' | 'dark' | 'system'

/** 周起始日：0=周日, 1=周一 */
export type WeekStart = 0 | 1

/** 时间格式：12 小时制 / 24 小时制 */
export type TimeFormat = 12 | 24

export interface AppSettings {
  theme: ThemeMode
  weekStart: WeekStart
  timeFormat: TimeFormat
  autoStart: boolean
  minimizeToTray: boolean
  soundEnabled: boolean
  /** 免打扰开始（本地 HH:mm），null=不启用 */
  dndStart: string | null
  /** 免打扰结束（本地 HH:mm） */
  dndEnd: string | null
  /** 自动备份（每天启动时检查） */
  autoBackup: boolean
}

export const DEFAULT_SETTINGS: AppSettings = {
  theme: 'system',
  weekStart: 1,
  timeFormat: 24,
  autoStart: false,
  minimizeToTray: true,
  soundEnabled: true,
  dndStart: null,
  dndEnd: null,
  autoBackup: true,
}
