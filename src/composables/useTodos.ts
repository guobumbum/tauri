/**
 * 待办操作组合式函数 —— 封装 store + Toast
 */
import type { CreateTodoDto, UpdateTodoDto } from '@/types/todo'
import { useTodosStore } from '@/stores/todos'
import { useUiStore } from '@/stores/ui'

export function useTodos() {
  const store = useTodosStore()
  const ui = useUiStore()

  async function create(dto: CreateTodoDto) {
    const todo = await store.createTodo(dto)
    if (todo)
      ui.addToast('已添加待办', 'success')
    else
      ui.addToast('添加失败', 'error')
    return todo
  }

  async function update(id: string, dto: UpdateTodoDto) {
    const todo = await store.updateTodo(id, dto)
    if (todo)
      ui.addToast('已更新', 'success')
    else
      ui.addToast('更新失败', 'error')
    return todo
  }

  async function remove(id: string) {
    const ok = await store.deleteTodo(id)
    if (ok)
      ui.addToast('已删除', 'info')
    else
      ui.addToast('删除失败', 'error')
    return ok
  }

  async function toggle(id: string) {
    return store.toggleTodo(id)
  }

  return { ...store, create, update, remove, toggle }
}
