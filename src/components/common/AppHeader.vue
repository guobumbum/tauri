<script setup lang="ts">
import { useRoute, useRouter } from 'vue-router'
import { useSearchStore } from '@/stores/search'
import { useUiStore } from '@/stores/ui'
import { VIEW_TABS } from '@/utils/constants'
import ThemeToggle from './ThemeToggle.vue'

const route = useRoute()
const router = useRouter()
const ui = useUiStore()
const search = useSearchStore()

function isActive(path: string): boolean {
  return route.path === path || route.path.startsWith(`${path}/`)
}

function goToday() {
  ui.goToday()
  router.push('/today')
}

function onSearch() {
  search.openSearch()
}

function onCreate() {
  ui.openQuickCreate()
}
</script>

<template>
  <header class="flex h-14 shrink-0 items-center gap-2 border-b border-border bg-bg-secondary px-4">
    <!-- Logo -->
    <div class="flex items-center gap-2 pr-2">
      <span class="flex h-7 w-7 items-center justify-center rounded-md bg-accent text-sm font-bold text-white">
        日
      </span>
      <span class="hidden text-sm font-medium sm:inline">日程</span>
    </div>

    <div class="mx-2 h-5 w-px bg-border" />

    <!-- 视图切换 -->
    <nav class="flex items-center gap-0.5">
      <button
        v-for="tab in VIEW_TABS"
        :key="tab.type"
        class="rounded-md px-3 py-1.5 text-sm transition"
        :class="isActive(tab.path)
          ? 'bg-bg-tertiary text-text-primary'
          : 'text-text-secondary hover:text-text-primary'"
        @click="router.push(tab.path)"
      >
        {{ tab.label }}
      </button>
      <button
        class="rounded-md px-3 py-1.5 text-sm transition"
        :class="isActive('/todos')
          ? 'bg-bg-tertiary text-text-primary'
          : 'text-text-secondary hover:text-text-primary'"
        @click="router.push('/todos')"
      >
        待办
      </button>
      <button
        class="rounded-md px-3 py-1.5 text-sm transition"
        :class="isActive('/focus')
          ? 'bg-bg-tertiary text-text-primary'
          : 'text-text-secondary hover:text-text-primary'"
        @click="router.push('/focus')"
      >
        专注
      </button>
    </nav>

    <div class="flex-1" />

    <!-- 今天 -->
    <button
      class="rounded-md px-3 py-1.5 text-sm text-text-secondary transition hover:bg-bg-tertiary hover:text-text-primary"
      @click="goToday"
    >
      今天
    </button>

    <!-- 搜索 -->
    <button
      class="rounded-md px-3 py-1.5 text-sm text-text-secondary transition hover:bg-bg-tertiary hover:text-text-primary"
      @click="onSearch"
    >
      搜索
    </button>

    <!-- 新建 -->
    <button
      class="rounded-md bg-accent px-3 py-1.5 text-sm font-medium text-white transition hover:bg-accent-hover"
      @click="onCreate"
    >
      + 新建
    </button>

    <ThemeToggle />

    <!-- 设置 -->
    <button
      class="rounded-md px-2 py-1.5 text-text-secondary transition hover:bg-bg-tertiary hover:text-text-primary"
      title="设置"
      @click="router.push('/settings')"
    >
      ⚙
    </button>
  </header>
</template>
