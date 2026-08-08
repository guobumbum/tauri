/**
 * 待办 Store —— 唯一待办数据来源
 */
import type { CreateTodoDto, Todo, TodoFilter, UpdateTodoDto } from '@/types/todo'
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke, isTauri } from '@/composables/useTauri'

export const useTodosStore = defineStore('todos', () => {
  const todos = ref<Todo[]>([])
  const loading = ref(false)
  const filter = ref<TodoFilter>({ completed: false })

  async function fetchTodos() {
    if (!isTauri()) {
      todos.value = []
      return
    }
    loading.value = true
    try {
      todos.value = await invoke<Todo[]>('list_todos', { filter: filter.value })
    }
    catch (e) {
      console.error('[todos] fetchTodos 失败:', e)
    }
    finally {
      loading.value = false
    }
  }

  async function createTodo(dto: CreateTodoDto): Promise<Todo | null> {
    if (!isTauri())
      return null
    try {
      const todo = await invoke<Todo>('create_todo', { payload: dto })
      await fetchTodos()
      return todo
    }
    catch (e) {
      console.error('[todos] createTodo 失败:', e)
      return null
    }
  }

  async function updateTodo(id: string, dto: UpdateTodoDto): Promise<Todo | null> {
    if (!isTauri())
      return null
    try {
      const todo = await invoke<Todo>('update_todo', { id, payload: dto })
      await fetchTodos()
      return todo
    }
    catch (e) {
      console.error('[todos] updateTodo 失败:', e)
      return null
    }
  }

  async function deleteTodo(id: string): Promise<boolean> {
    if (!isTauri())
      return false
    try {
      await invoke('delete_todo', { id })
      todos.value = todos.value.filter(t => t.id !== id)
      return true
    }
    catch (e) {
      console.error('[todos] deleteTodo 失败:', e)
      return false
    }
  }

  /** 勾选完成/取消 —— 乐观更新 */
  async function toggleTodo(id: string): Promise<boolean> {
    if (!isTauri())
      return false
    // 乐观切换本地状态
    const idx = todos.value.findIndex(t => t.id === id)
    if (idx >= 0) {
      const t = todos.value[idx]
      todos.value[idx] = { ...t, completed: !t.completed }
    }
    try {
      await invoke<Todo>('toggle_todo', { id })
      return true
    }
    catch (e) {
      // 回滚
      if (idx >= 0) {
        const t = todos.value[idx]
        todos.value[idx] = { ...t, completed: !t.completed }
      }
      console.error('[todos] toggleTodo 失败:', e)
      return false
    }
  }

  function setFilter(f: TodoFilter) {
    filter.value = f
  }

  return {
    todos,
    loading,
    filter,
    fetchTodos,
    createTodo,
    updateTodo,
    deleteTodo,
    toggleTodo,
    setFilter,
  }
})
