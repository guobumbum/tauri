/**
 * 搜索 Store —— FTS5 全文搜索日程
 */
import type { AppEvent } from '@/types/event'
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke, isTauri } from '@/composables/useTauri'

export const useSearchStore = defineStore('search', () => {
  const query = ref('')
  const results = ref<AppEvent[]>([])
  const loading = ref(false)
  const open = ref(false)

  async function search() {
    const q = query.value.trim()
    if (!q) {
      results.value = []
      return
    }
    if (!isTauri()) {
      results.value = []
      return
    }
    loading.value = true
    try {
      results.value = await invoke<AppEvent[]>('search_events', {
        query: q,
        limit: 50,
      })
    }
    catch (e) {
      console.error('[search] search 失败:', e)
      results.value = []
    }
    finally {
      loading.value = false
    }
  }

  function openSearch() {
    open.value = true
  }

  function closeSearch() {
    open.value = false
    query.value = ''
    results.value = []
  }

  function setQuery(q: string) {
    query.value = q
  }

  return { query, results, loading, open, search, openSearch, closeSearch, setQuery }
})
