<script setup lang="ts">
import type { Todo } from '@/types/todo'
import { computed } from 'vue'
import { useTodos } from '@/composables/useTodos'
import { PRIORITY_COLORS, PRIORITY_LABELS } from '@/types/todo'
import { dayjs, formatDate, toLocal } from '@/utils/date'

const props = defineProps<{ todo: Todo }>()
const { toggle, remove } = useTodos()

const isOverdue = computed(() => {
  if (!props.todo.dueDate || props.todo.completed)
    return false
  return toLocal(props.todo.dueDate).isBefore(dayjs())
})

const dueLabel = computed(() => {
  if (!props.todo.dueDate)
    return ''
  const d = toLocal(props.todo.dueDate)
  const today = dayjs().startOf('day')
  if (d.isSame(today, 'day'))
    return '今天'
  if (d.isSame(today.add(1, 'day'), 'day'))
    return '明天'
  if (d.isSame(today.subtract(1, 'day'), 'day'))
    return '昨天'
  return formatDate(props.todo.dueDate)
})
</script>

<template>
  <li
    class="group flex items-center gap-3 rounded-lg border border-border bg-bg-secondary px-3 py-2.5 transition hover:border-accent/40"
  >
    <!-- 勾选 -->
    <button
      class="flex h-5 w-5 shrink-0 items-center justify-center rounded-full border-2 transition"
      :class="todo.completed
        ? 'border-accent bg-accent text-white'
        : 'border-border hover:border-accent'"
      @click="toggle(todo.id)"
    >
      <svg v-if="todo.completed" class="h-3 w-3" viewBox="0 0 12 12" fill="none">
        <path d="M2.5 6L5 8.5L9.5 3.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" />
      </svg>
    </button>

    <!-- 优先级圆点 -->
    <span
      v-if="todo.priority > 0"
      class="h-2 w-2 shrink-0 rounded-full"
      :style="{ backgroundColor: PRIORITY_COLORS[todo.priority] }"
      :title="`优先级：${PRIORITY_LABELS[todo.priority]}`"
    />

    <!-- 标题 + 截止 -->
    <div class="flex flex-1 items-center gap-2 overflow-hidden">
      <span
        class="truncate text-sm"
        :class="todo.completed ? 'text-text-muted line-through' : 'text-text-primary'"
      >
        {{ todo.title }}
      </span>
      <span
        v-if="dueLabel"
        class="shrink-0 text-xs"
        :class="isOverdue ? 'text-danger' : 'text-text-muted'"
      >
        {{ dueLabel }}
      </span>
    </div>

    <!-- 分类 -->
    <span v-if="todo.category" class="shrink-0 text-xs text-text-muted">
      {{ todo.category }}
    </span>

    <!-- 删除（hover 显示） -->
    <button
      class="shrink-0 text-text-muted opacity-0 transition hover:text-danger group-hover:opacity-100"
      title="删除"
      @click="remove(todo.id)"
    >
      ×
    </button>
  </li>
</template>
