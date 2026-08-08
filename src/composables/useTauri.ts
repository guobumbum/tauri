import type { Event as TauriEvent, UnlistenFn } from '@tauri-apps/api/event'
/**
 * Tauri IPC 封装 —— 前端所有 invoke/listen 统一走这里
 * (架构铁律：组件不直接调 invoke，走 composables/useTauri.ts)
 */
import { invoke as tauriInvoke } from '@tauri-apps/api/core'
import { listen as tauriListen } from '@tauri-apps/api/event'

/** 是否运行在 Tauri 环境中（用于纯 Web 调试降级） */
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

/** 调用后端 #[tauri::command]，非 Tauri 环境抛友好错误 */
export async function invoke<T>(
  cmd: string,
  args?: Record<string, unknown>,
): Promise<T> {
  if (!isTauri()) {
    throw new Error(`invoke('${cmd}') 仅在 Tauri 桌面环境可用`)
  }
  return tauriInvoke<T>(cmd, args)
}

/** 监听后端 emit 的事件，返回取消监听函数 */
export async function on<T>(
  event: string,
  handler: (payload: T) => void,
): Promise<UnlistenFn> {
  if (!isTauri()) {
    return () => {}
  }
  return tauriListen<T>(event, (e: TauriEvent<T>) => handler(e.payload))
}
