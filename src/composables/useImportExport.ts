import { open, save } from '@tauri-apps/plugin-dialog'
import { readTextFile, writeTextFile } from '@tauri-apps/plugin-fs'
/**
 * 导入导出组合式函数 —— 调后端生成内容 + Tauri dialog 选文件
 */
import { invoke, isTauri } from '@/composables/useTauri'
import { useUiStore } from '@/stores/ui'

export function useImportExport() {
  const ui = useUiStore()

  async function exportIcs() {
    if (!isTauri())
      return
    try {
      const content = await invoke<string>('export_ics')
      const path = await save({
        defaultPath: 'richeng-calendar.ics',
        filters: [{ name: 'iCalendar', extensions: ['ics'] }],
      })
      if (path) {
        await writeTextFile(path, content)
        ui.addToast('已导出 .ics', 'success')
      }
    }
    catch (e) {
      console.error('[export] ics 失败:', e)
      ui.addToast('导出失败', 'error')
    }
  }

  async function exportJson() {
    if (!isTauri())
      return
    try {
      const content = await invoke<string>('export_json')
      const path = await save({
        defaultPath: 'richeng-backup.json',
        filters: [{ name: 'JSON', extensions: ['json'] }],
      })
      if (path) {
        await writeTextFile(path, content)
        ui.addToast('已导出 JSON 备份', 'success')
      }
    }
    catch (e) {
      console.error('[export] json 失败:', e)
      ui.addToast('导出失败', 'error')
    }
  }

  async function exportCsv() {
    if (!isTauri())
      return
    try {
      const content = await invoke<string>('export_csv')
      const path = await save({
        defaultPath: 'richeng-events.csv',
        filters: [{ name: 'CSV', extensions: ['csv'] }],
      })
      if (path) {
        await writeTextFile(path, content)
        ui.addToast('已导出 CSV', 'success')
      }
    }
    catch (e) {
      console.error('[export] csv 失败:', e)
      ui.addToast('导出失败', 'error')
    }
  }

  async function importIcs() {
    if (!isTauri())
      return
    try {
      const path = await open({
        filters: [{ name: 'iCalendar', extensions: ['ics'] }],
        multiple: false,
      })
      if (typeof path !== 'string')
        return
      const content = await readTextFile(path)
      const count = await invoke<number>('import_ics', { content })
      ui.addToast(`已导入 ${count} 条日程`, 'success')
    }
    catch (e) {
      console.error('[import] ics 失败:', e)
      ui.addToast('导入失败', 'error')
    }
  }

  async function importJson() {
    if (!isTauri())
      return
    try {
      const path = await open({
        filters: [{ name: 'JSON', extensions: ['json'] }],
        multiple: false,
      })
      if (typeof path !== 'string')
        return
      const content = await readTextFile(path)
      const count = await invoke<number>('import_json', { content })
      ui.addToast(`已恢复 ${count} 条日程`, 'success')
    }
    catch (e) {
      console.error('[import] json 失败:', e)
      ui.addToast('导入失败', 'error')
    }
  }

  return { exportIcs, exportJson, exportCsv, importIcs, importJson }
}
