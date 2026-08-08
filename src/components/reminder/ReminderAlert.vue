<script setup lang="ts">
import { useReminders } from '@/composables/useReminders'
import { formatTime } from '@/utils/date'

const { activeReminders, dismiss, snooze } = useReminders()
</script>

<template>
  <Teleport to="body">
    <div class="pointer-events-none fixed right-4 top-4 z-50 flex flex-col gap-2">
      <TransitionGroup
        enter-active-class="transition duration-200 ease-out"
        enter-from-class="translate-x-4 opacity-0"
        leave-active-class="transition duration-200 ease-in"
        leave-to-class="translate-x-4 opacity-0"
      >
        <div
          v-for="r in activeReminders"
          :key="r.id"
          class="pointer-events-auto w-72 rounded-lg border-l-4 bg-bg-primary p-3 shadow-xl"
          :style="{ borderLeftColor: r.eventColor }"
        >
          <div class="flex items-start gap-2">
            <span
              class="mt-1 h-2 w-2 shrink-0 rounded-full"
              :style="{ backgroundColor: r.eventColor }"
            />
            <div class="flex-1">
              <p class="text-sm font-medium">
                {{ r.eventTitle }}
              </p>
              <p class="mt-0.5 text-xs text-text-muted">
                {{ formatTime(r.eventStart) }} 开始
              </p>
            </div>
            <button
              class="shrink-0 text-text-muted hover:text-text-primary"
              @click="dismiss(r.id)"
            >
              ×
            </button>
          </div>
          <div class="mt-2 flex gap-1.5">
            <button
              class="flex-1 rounded-md bg-bg-tertiary px-2 py-1 text-xs text-text-secondary transition hover:text-text-primary"
              @click="snooze(r.id, 5)"
            >
              5 分钟后
            </button>
            <button
              class="flex-1 rounded-md bg-bg-tertiary px-2 py-1 text-xs text-text-secondary transition hover:text-text-primary"
              @click="snooze(r.id, 15)"
            >
              15 分钟后
            </button>
            <button
              class="flex-1 rounded-md bg-accent px-2 py-1 text-xs text-white transition hover:bg-accent-hover"
              @click="dismiss(r.id)"
            >
              知道了
            </button>
          </div>
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>
