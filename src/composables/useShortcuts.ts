/**
 * 快捷键组合式函数 —— 应用内快捷键（技术设计 5.4）
 * 全局快捷键通过 Tauri globalShortcut 插件注册，此处处理应用内按键。
 */
import { onMounted, onUnmounted } from 'vue'
import { useRouter } from 'vue-router'
import { useSearchStore } from '@/stores/search'
import { useUiStore } from '@/stores/ui'

export interface ShortcutBinding {
  key: string
  ctrl?: boolean
  shift?: boolean
  alt?: boolean
  action: () => void
}

function match(e: KeyboardEvent, b: ShortcutBinding): boolean {
  return (
    e.key.toLowerCase() === b.key.toLowerCase()
    && !!b.ctrl === (e.ctrlKey || e.metaKey)
    && !!b.shift === e.shiftKey
    && !!b.alt === e.altKey
  )
}

export function useShortcuts(extra: ShortcutBinding[] = []) {
  const router = useRouter()
  const ui = useUiStore()
  const search = useSearchStore()

  const defaults: ShortcutBinding[] = [
    { key: 't', action: () => router.push('/today') },
    { key: '1', action: () => router.push('/day') },
    { key: '2', action: () => router.push('/week') },
    { key: '3', action: () => router.push('/month') },
    { key: '4', action: () => router.push('/todos') },
    { key: '5', action: () => router.push('/agenda') },
    { key: '6', action: () => router.push('/focus') },
    { key: ',', ctrl: true, action: () => router.push('/settings') },
    { key: 'n', ctrl: true, action: () => ui.openQuickCreate() },
    { key: 'f', ctrl: true, action: () => search.openSearch() },
    { key: 'escape', action: () => {
      ui.closeQuickCreate()
      ui.closeEventEditor()
      search.closeSearch()
    } },
  ]

  const bindings = [...defaults, ...extra]

  function handler(e: KeyboardEvent) {
    const target = e.target as HTMLElement
    const inField
      = target.tagName === 'INPUT'
        || target.tagName === 'TEXTAREA'
        || target.isContentEditable
    for (const b of bindings) {
      // 输入框中不触发单字符快捷键（仅允许带修饰键的），Escape 例外
      if (inField && !b.ctrl && !b.alt && b.key !== 'escape')
        continue
      if (match(e, b)) {
        e.preventDefault()
        b.action()
        return
      }
    }
  }

  onMounted(() => window.addEventListener('keydown', handler))
  onUnmounted(() => window.removeEventListener('keydown', handler))
}
