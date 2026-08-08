<script setup lang="ts">
import { useUiStore } from '@/stores/ui'

const ui = useUiStore()
</script>

<template>
  <div class="pointer-events-none fixed bottom-10 left-1/2 z-50 flex -translate-x-1/2 flex-col items-center gap-2">
    <TransitionGroup
      enter-active-class="transition duration-200 ease-out"
      enter-from-class="translate-y-2 opacity-0"
      leave-active-class="transition duration-200 ease-in"
      leave-to-class="translate-y-2 opacity-0"
    >
      <div
        v-for="t in ui.toasts"
        :key="t.id"
        class="pointer-events-auto flex min-w-48 max-w-sm items-center gap-3 rounded-lg px-4 py-2 text-sm shadow-lg"
        :class="{
          'bg-bg-tertiary text-text-primary': t.type === 'info',
          'bg-accent text-white': t.type === 'success',
          'bg-danger text-white': t.type === 'error',
        }"
      >
        <span class="flex-1">{{ t.message }}</span>
        <button
          v-if="t.undo"
          class="shrink-0 font-medium underline underline-offset-2 hover:opacity-80"
          @click.stop="t.undo(); ui.removeToast(t.id)"
        >
          撤销
        </button>
        <button
          class="shrink-0 opacity-60 hover:opacity-100"
          @click.stop="ui.removeToast(t.id)"
        >
          ×
        </button>
      </div>
    </TransitionGroup>
  </div>
</template>
