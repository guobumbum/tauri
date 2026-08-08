<script setup lang="ts">
import { onMounted } from 'vue'
import AppHeader from '@/components/common/AppHeader.vue'
import Sidebar from '@/components/common/Sidebar.vue'
import StatusBar from '@/components/common/StatusBar.vue'
import ToastContainer from '@/components/common/Toast.vue'
import EventForm from '@/components/event/EventForm.vue'
import QuickCreate from '@/components/event/QuickCreate.vue'
import ReminderAlert from '@/components/reminder/ReminderAlert.vue'
import SearchPanel from '@/components/search/SearchPanel.vue'
import { useReminders } from '@/composables/useReminders'
import { useShortcuts } from '@/composables/useShortcuts'
import { useTheme } from '@/composables/useTheme'
import { useSettingsStore } from '@/stores/settings'

useShortcuts()
const { apply } = useTheme()
const settings = useSettingsStore()
const { startListening } = useReminders()

onMounted(() => {
  apply(settings.settings.theme)
  startListening()
})
</script>

<template>
  <div class="flex h-full flex-col bg-bg-primary text-text-primary">
    <AppHeader />
    <div class="flex flex-1 overflow-hidden">
      <Sidebar />
      <main class="flex-1 overflow-auto">
        <RouterView />
      </main>
    </div>
    <StatusBar />
    <ToastContainer />
    <QuickCreate />
    <EventForm />
    <ReminderAlert />
    <SearchPanel />
  </div>
</template>
