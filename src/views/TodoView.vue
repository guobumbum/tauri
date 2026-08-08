<script setup lang="ts">
import type { Priority } from '@/types/todo'
import { computed, onMounted, ref } from 'vue'
import TodoItem from '@/components/todo/TodoItem.vue'
import { useTodos } from '@/composables/useTodos'
import { useTodosStore } from '@/stores/todos'
import { PRIORITY_LABELS } from '@/types/todo'
import { dayjs, toUtcIso } from '@/utils/date'

const store = useTodosStore()
const { create } = useTodos()

const newTitle = ref('')
const newPriority = ref<Priority>(0)
const newDueDate = ref('')
const showOptions = ref(false)

type FilterTab = 'active' | 'completed' | 'all'
const activeTab = ref<FilterTab>('active')

const filter = computed(() => {
  if (activeTab.value === 'active')
    return { completed: false }
  if (activeTab.value === 'completed')
    return { completed: true }
  return {}
})

const counts = computed(() => {
  const all = store.todos
  return {
    active: all.filter(t => !t.completed).length,
    completed: all.filter(t => t.completed).length,
    all: all.length,
  }
})

async function submit() {
  if (!newTitle.value.trim())
    return
  await create({
    title: newTitle.value.trim(),
    priority: newPriority.value || undefined,
    dueDate: newDueDate.value
      ? toUtcIso(dayjs(newDueDate.value).startOf('day'))
      : undefined,
  })
  newTitle.value = ''
  newPriority.value = 0
  newDueDate.value = ''
  showOptions.value = false
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === 'Enter') {
    e.preventDefault()
    submit()
  }
}

async function switchTab(tab: FilterTab) {
  activeTab.value = tab
  store.setFilter(filter.value)
  await store.fetchTodos()
}

onMounted(async () => {
  store.setFilter(filter.value)
  await store.fetchTodos()
})
</script>

<template>
  <section class="mx-auto flex h-full max-w-2xl flex-col p-6">
    <header class="mb-6">
      <h1 class="text-2xl font-semibold">
        待办
      </h1>
      <p class="mt-1 text-sm text-text-secondary">
        无时间约束的任务清单
      </p>
    </header>

    <!-- 新建输入 -->
    <div class="mb-4">
      <div class="flex items-center gap-2 rounded-lg border border-border bg-bg-secondary px-3 py-2">
        <span class="text-text-muted">+</span>
        <input
          v-model="newTitle"
          type="text"
          placeholder="添加待办…（回车确认）"
          class="flex-1 bg-transparent text-sm outline-none placeholder:text-text-muted"
          @focus="showOptions = true"
          @keydown="onKeydown"
        >
        <button
          v-if="newTitle"
          class="text-xs text-accent hover:underline"
          @click="showOptions = !showOptions"
        >
          {{ showOptions ? '收起' : '选项' }}
        </button>
      </div>

      <!-- 展开选项 -->
      <Transition
        enter-active-class="transition duration-150 ease-out"
        enter-from-class="opacity-0 -translate-y-1"
        leave-active-class="transition duration-100 ease-in"
        leave-to-class="opacity-0 -translate-y-1"
      >
        <div v-if="showOptions && newTitle" class="mt-2 flex items-center gap-3 rounded-lg border border-border bg-bg-secondary px-3 py-2 text-sm">
          <div class="flex items-center gap-1.5">
            <span class="text-text-muted">优先级</span>
            <div class="flex gap-0.5">
              <button
                v-for="p in ([0, 1, 2, 3] as Priority[])"
                :key="p"
                class="rounded px-2 py-0.5 text-xs transition"
                :class="newPriority === p
                  ? 'bg-accent text-white'
                  : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
                @click="newPriority = p"
              >
                {{ PRIORITY_LABELS[p] }}
              </button>
            </div>
          </div>
          <div class="flex items-center gap-1.5">
            <span class="text-text-muted">截止</span>
            <input
              v-model="newDueDate"
              type="date"
              class="rounded border border-border bg-bg-tertiary px-2 py-0.5 text-xs outline-none focus:border-accent"
            >
          </div>
        </div>
      </Transition>
    </div>

    <!-- 过滤标签 -->
    <div class="mb-4 flex gap-1">
      <button
        v-for="tab in (['active', 'completed', 'all'] as FilterTab[])"
        :key="tab"
        class="rounded-md px-3 py-1 text-sm transition"
        :class="activeTab === tab
          ? 'bg-bg-tertiary text-text-primary'
          : 'text-text-secondary hover:text-text-primary'"
        @click="switchTab(tab)"
      >
        {{ tab === 'active' ? '未完成' : tab === 'completed' ? '已完成' : '全部' }}
        <span class="ml-1 text-xs text-text-muted">{{ counts[tab] }}</span>
      </button>
    </div>

    <!-- 列表 -->
    <div class="flex-1 overflow-y-auto">
      <template v-if="store.loading">
        <p class="text-text-secondary">
          加载中…
        </p>
      </template>
      <template v-else-if="store.todos.length">
        <ul class="space-y-2">
          <TodoItem v-for="todo in store.todos" :key="todo.id" :todo="todo" />
        </ul>
      </template>
      <template v-else>
        <div class="flex h-full flex-col items-center justify-center text-center">
          <p class="text-text-secondary">
            {{ activeTab === 'active' ? '没有未完成的待办' : activeTab === 'completed' ? '还没有完成过待办' : '待办清单为空' }}
          </p>
        </div>
      </template>
    </div>
  </section>
</template>
