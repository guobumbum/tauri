/**
 * 标签 Store —— 标签 CRUD + 日程关联
 */
import type { CreateTagDto, Tag, UpdateTagDto } from '@/types/tag'
import { defineStore } from 'pinia'
import { ref } from 'vue'
import { invoke, isTauri } from '@/composables/useTauri'

export const useTagsStore = defineStore('tags', () => {
  const tags = ref<Tag[]>([])
  const loading = ref(false)
  /** 当前选中的筛选标签 id，null=全部 */
  const activeTagId = ref<string | null>(null)

  async function fetchTags() {
    if (!isTauri()) {
      tags.value = []
      return
    }
    loading.value = true
    try {
      tags.value = await invoke<Tag[]>('list_tags')
    }
    catch (e) {
      console.error('[tags] fetchTags 失败:', e)
    }
    finally {
      loading.value = false
    }
  }

  async function createTag(dto: CreateTagDto): Promise<Tag | null> {
    if (!isTauri())
      return null
    try {
      const tag = await invoke<Tag>('create_tag', { payload: dto })
      await fetchTags()
      return tag
    }
    catch (e) {
      console.error('[tags] createTag 失败:', e)
      return null
    }
  }

  async function updateTag(id: string, dto: UpdateTagDto): Promise<Tag | null> {
    if (!isTauri())
      return null
    try {
      const tag = await invoke<Tag>('update_tag', { id, payload: dto })
      await fetchTags()
      return tag
    }
    catch (e) {
      console.error('[tags] updateTag 失败:', e)
      return null
    }
  }

  async function deleteTag(id: string): Promise<boolean> {
    if (!isTauri())
      return false
    try {
      await invoke('delete_tag', { id })
      if (activeTagId.value === id)
        activeTagId.value = null
      await fetchTags()
      return true
    }
    catch (e) {
      console.error('[tags] deleteTag 失败:', e)
      return false
    }
  }

  /** 设置日程的标签（全量覆盖） */
  async function setEventTags(eventId: string, tagIds: string[]): Promise<boolean> {
    if (!isTauri())
      return false
    try {
      await invoke('set_event_tags', { eventId, tagIds })
      return true
    }
    catch (e) {
      console.error('[tags] setEventTags 失败:', e)
      return false
    }
  }

  /** 查询日程的标签 id 列表 */
  async function getEventTags(eventId: string): Promise<string[]> {
    if (!isTauri())
      return []
    try {
      return await invoke<string[]>('get_event_tags', { eventId })
    }
    catch (e) {
      console.error('[tags] getEventTags 失败:', e)
      return []
    }
  }

  function setActiveTag(id: string | null) {
    activeTagId.value = id
  }

  /** 按 id 查标签 */
  function tagById(id: string): Tag | undefined {
    return tags.value.find(t => t.id === id)
  }

  return {
    tags,
    loading,
    activeTagId,
    fetchTags,
    createTag,
    updateTag,
    deleteTag,
    setEventTags,
    getEventTags,
    setActiveTag,
    tagById,
  }
})
