/**
 * 备份组合式函数 —— 调后端备份/列表/恢复/删除
 */
import { invoke, isTauri } from '@/composables/useTauri'
import { useUiStore } from '@/stores/ui'
import { toLocal } from '@/utils/date'

export interface BackupInfo {
  filename: string
  path: string
  sizeBytes: number
  createdAt: string
}

export function useBackup() {
  const ui = useUiStore()

  async function createBackup(): Promise<string | null> {
    if (!isTauri())
      return null
    try {
      const filename = await invoke<string>('create_backup')
      ui.addToast('备份已创建', 'success')
      return filename
    }
    catch (e) {
      console.error('[backup] create 失败:', e)
      ui.addToast('备份失败', 'error')
      return null
    }
  }

  async function listBackups(): Promise<BackupInfo[]> {
    if (!isTauri())
      return []
    try {
      return await invoke<BackupInfo[]>('list_backups')
    }
    catch (e) {
      console.error('[backup] list 失败:', e)
      return []
    }
  }

  async function restoreBackup(filename: string): Promise<boolean> {
    if (!isTauri())
      return false
    try {
      await invoke<string>('restore_backup', { backupFilename: filename })
      ui.addToast('恢复成功，请重启应用', 'success', 6000)
      return true
    }
    catch (e) {
      console.error('[backup] restore 失败:', e)
      ui.addToast('恢复失败', 'error')
      return false
    }
  }

  async function deleteBackup(filename: string): Promise<boolean> {
    if (!isTauri())
      return false
    try {
      await invoke('delete_backup', { backupFilename: filename })
      ui.addToast('备份已删除', 'info')
      return true
    }
    catch (e) {
      console.error('[backup] delete 失败:', e)
      ui.addToast('删除失败', 'error')
      return false
    }
  }

  function formatSize(bytes: number): string {
    if (bytes < 1024)
      return `${bytes} B`
    if (bytes < 1024 * 1024)
      return `${(bytes / 1024).toFixed(1)} KB`
    return `${(bytes / 1024 / 1024).toFixed(1)} MB`
  }

  function formatDate(iso: string): string {
    try {
      return toLocal(iso).format('MM-DD HH:mm')
    }
    catch {
      return iso
    }
  }

  return { createBackup, listBackups, restoreBackup, deleteBackup, formatSize, formatDate }
}
