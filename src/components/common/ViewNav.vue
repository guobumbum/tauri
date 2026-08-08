<script setup lang="ts">
import type { Dayjs } from 'dayjs'
import { useUiStore } from '@/stores/ui'

const props = defineProps<{
  title: string
  subtitle: string
  date: Dayjs
}>()

const emit = defineEmits<{
  prev: []
  next: []
  today: []
  create: []
}>()

const ui = useUiStore()

function onCreate() {
  ui.openQuickCreate()
}

// 标记 props 使用（避免 lint 误报未用）
void props
</script>

<template>
  <header class="mb-4 flex items-center justify-between">
    <div>
      <h1 class="text-2xl font-semibold">
        {{ title }}
      </h1>
      <p class="mt-1 text-sm text-text-secondary">
        {{ subtitle }}
      </p>
    </div>
    <div class="flex items-center gap-1">
      <button
        class="rounded-md px-2 py-1 text-text-secondary hover:bg-bg-tertiary hover:text-text-primary"
        title="上一个"
        @click="emit('prev')"
      >
        ‹
      </button>
      <button
        class="rounded-md px-3 py-1 text-sm text-text-secondary hover:bg-bg-tertiary hover:text-text-primary"
        @click="emit('today')"
      >
        今天
      </button>
      <button
        class="rounded-md px-2 py-1 text-text-secondary hover:bg-bg-tertiary hover:text-text-primary"
        title="下一个"
        @click="emit('next')"
      >
        ›
      </button>
      <button
        class="ml-2 rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-white transition hover:bg-accent-hover"
        @click="onCreate"
      >
        + 新建
      </button>
    </div>
  </header>
</template>
