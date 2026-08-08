<script setup lang="ts">
import type { BackupInfo } from '@/composables/useBackup'
import type { ThemeMode, TimeFormat, WeekStart } from '@/types/settings'
import { computed, onMounted, ref } from 'vue'
import { useBackup } from '@/composables/useBackup'
import { useImportExport } from '@/composables/useImportExport'
import { useSettingsStore } from '@/stores/settings'
import { loadCategoryColors, saveCategoryColors } from '@/utils/categoryColors'
import { EVENT_COLORS } from '@/utils/constants'

const store = useSettingsStore()
const s = store.settings
const { exportIcs, exportJson, exportCsv, importIcs, importJson } = useImportExport()
const { createBackup, listBackups, restoreBackup, deleteBackup, formatSize, formatDate } = useBackup()

const backups = ref<BackupInfo[]>([])

async function refreshBackups() {
  backups.value = await listBackups()
}

async function onCreateBackup() {
  await createBackup()
  await refreshBackups()
}

async function onRestore(filename: string) {
  await restoreBackup(filename)
}

async function onDelete(filename: string) {
  await deleteBackup(filename)
  await refreshBackups()
}

onMounted(refreshBackups)

// === 分类颜色规则 ===
const categoryColors = ref<Record<string, string>>({})
const newCategoryName = ref('')
const newCategoryColor = ref(EVENT_COLORS[0])

const categoryEntries = computed(() => Object.entries(categoryColors.value))

function refreshCategoryColors() {
  categoryColors.value = loadCategoryColors()
}

function addCategoryColor() {
  const name = newCategoryName.value.trim()
  if (!name)
    return
  categoryColors.value = { ...categoryColors.value, [name]: newCategoryColor.value }
  saveCategoryColors(categoryColors.value)
  newCategoryName.value = ''
  newCategoryColor.value = EVENT_COLORS[0]
}

function onCategoryColorChange(name: string, color: string) {
  categoryColors.value = { ...categoryColors.value, [name]: color }
  saveCategoryColors(categoryColors.value)
}

function deleteCategoryColor(name: string) {
  const map = { ...categoryColors.value }
  delete map[name]
  categoryColors.value = map
  saveCategoryColors(map)
}

onMounted(refreshCategoryColors)

const themeOptions: { value: ThemeMode, label: string }[] = [
  { value: 'light', label: '浅色' },
  { value: 'dark', label: '深色' },
  { value: 'system', label: '跟随系统' },
]

const weekStartOptions: { value: WeekStart, label: string }[] = [
  { value: 1, label: '周一' },
  { value: 0, label: '周日' },
]

const timeFormatOptions: { value: TimeFormat, label: string }[] = [
  { value: 24, label: '24 小时' },
  { value: 12, label: '12 小时' },
]
</script>

<template>
  <section class="mx-auto max-w-2xl p-6">
    <h1 class="mb-6 text-2xl font-semibold">
      设置
    </h1>

    <!-- 外观 -->
    <div class="mb-8">
      <h2 class="mb-3 text-sm font-medium uppercase tracking-wide text-text-muted">
        外观
      </h2>
      <div class="space-y-4 rounded-lg border border-border bg-bg-secondary p-4">
        <div class="flex items-center justify-between">
          <span>主题</span>
          <div class="flex gap-1">
            <button
              v-for="opt in themeOptions"
              :key="opt.value"
              class="rounded-md px-3 py-1.5 text-sm transition"
              :class="s.theme === opt.value
                ? 'bg-accent text-white'
                : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
              @click="store.updateTheme(opt.value)"
            >
              {{ opt.label }}
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- 日期与时间 -->
    <div class="mb-8">
      <h2 class="mb-3 text-sm font-medium uppercase tracking-wide text-text-muted">
        日期与时间
      </h2>
      <div class="space-y-4 rounded-lg border border-border bg-bg-secondary p-4">
        <div class="flex items-center justify-between">
          <span>周起始日</span>
          <div class="flex gap-1">
            <button
              v-for="opt in weekStartOptions"
              :key="opt.value"
              class="rounded-md px-3 py-1.5 text-sm transition"
              :class="s.weekStart === opt.value
                ? 'bg-accent text-white'
                : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
              @click="store.updateWeekStart(opt.value)"
            >
              {{ opt.label }}
            </button>
          </div>
        </div>
        <div class="flex items-center justify-between">
          <span>时间格式</span>
          <div class="flex gap-1">
            <button
              v-for="opt in timeFormatOptions"
              :key="opt.value"
              class="rounded-md px-3 py-1.5 text-sm transition"
              :class="s.timeFormat === opt.value
                ? 'bg-accent text-white'
                : 'bg-bg-tertiary text-text-secondary hover:text-text-primary'"
              @click="store.updateTimeFormat(opt.value)"
            >
              {{ opt.label }}
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- 系统集成 -->
    <div class="mb-8">
      <h2 class="mb-3 text-sm font-medium uppercase tracking-wide text-text-muted">
        系统
      </h2>
      <div class="space-y-4 rounded-lg border border-border bg-bg-secondary p-4">
        <label class="flex cursor-pointer items-center justify-between">
          <span>关闭窗口时最小化到托盘</span>
          <input
            type="checkbox"
            class="h-4 w-4 accent-[var(--accent)]"
            :checked="s.minimizeToTray"
            @change="store.updateSetting('minimizeToTray', ($event.target as HTMLInputElement).checked)"
          >
        </label>
        <label class="flex cursor-pointer items-center justify-between">
          <span>声音提醒</span>
          <input
            type="checkbox"
            class="h-4 w-4 accent-[var(--accent)]"
            :checked="s.soundEnabled"
            @change="store.updateSetting('soundEnabled', ($event.target as HTMLInputElement).checked)"
          >
        </label>
        <label class="flex cursor-pointer items-center justify-between">
          <span>开机自启</span>
          <input
            type="checkbox"
            class="h-4 w-4 accent-[var(--accent)]"
            :checked="s.autoStart"
            @change="store.updateSetting('autoStart', ($event.target as HTMLInputElement).checked)"
          >
        </label>
        <label class="flex cursor-pointer items-center justify-between">
          <div>
            <span>自动备份</span>
            <p class="text-xs text-text-muted">
              每天启动时自动备份（保留最近 10 份）
            </p>
          </div>
          <input
            type="checkbox"
            class="h-4 w-4 accent-[var(--accent)]"
            :checked="s.autoBackup"
            @change="store.updateSetting('autoBackup', ($event.target as HTMLInputElement).checked)"
          >
        </label>
      </div>

      <!-- 免打扰时段 -->
      <div class="mt-3 flex items-center justify-between border-t border-border pt-3">
        <div>
          <span>免打扰时段</span>
          <p class="text-xs text-text-muted">
            此时段时间不弹系统通知（应用内提醒仍显示）
          </p>
        </div>
        <div class="flex items-center gap-1.5">
          <input
            :value="s.dndStart || ''"
            type="time"
            class="rounded border border-border bg-bg-tertiary px-2 py-1 text-xs outline-none focus:border-accent"
            @change="store.updateSetting('dndStart', ($event.target as HTMLInputElement).value || null)"
          >
          <span class="text-xs text-text-muted">至</span>
          <input
            :value="s.dndEnd || ''"
            type="time"
            class="rounded border border-border bg-bg-tertiary px-2 py-1 text-xs outline-none focus:border-accent"
            @change="store.updateSetting('dndEnd', ($event.target as HTMLInputElement).value || null)"
          >
          <button
            v-if="s.dndStart"
            class="ml-1 text-xs text-text-muted hover:text-danger"
            @click="store.updateSetting('dndStart', null); store.updateSetting('dndEnd', null)"
          >
            清除
          </button>
        </div>
      </div>
    </div>

    <!-- 数据管理 -->
    <div class="mb-8">
      <h2 class="mb-3 text-sm font-medium uppercase tracking-wide text-text-muted">
        数据管理
      </h2>
      <div class="space-y-3 rounded-lg border border-border bg-bg-secondary p-4">
        <!-- 导出 -->
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm">
              导出数据
            </p>
            <p class="text-xs text-text-muted">
              .ics 可导入 Google/Outlook 日历，.json 为完整备份
            </p>
          </div>
          <div class="flex gap-1">
            <button
              class="rounded-md bg-bg-tertiary px-2.5 py-1.5 text-xs text-text-secondary transition hover:text-text-primary"
              @click="exportIcs"
            >
              .ics
            </button>
            <button
              class="rounded-md bg-bg-tertiary px-2.5 py-1.5 text-xs text-text-secondary transition hover:text-text-primary"
              @click="exportJson"
            >
              .json
            </button>
            <button
              class="rounded-md bg-bg-tertiary px-2.5 py-1.5 text-xs text-text-secondary transition hover:text-text-primary"
              @click="exportCsv"
            >
              .csv
            </button>
          </div>
        </div>

        <div class="border-t border-border" />

        <!-- 导入 -->
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm">
              导入数据
            </p>
            <p class="text-xs text-text-muted">
              从 .ics 或 .json 文件导入日程
            </p>
          </div>
          <div class="flex gap-1">
            <button
              class="rounded-md bg-bg-tertiary px-2.5 py-1.5 text-xs text-text-secondary transition hover:text-text-primary"
              @click="importIcs"
            >
              导入 .ics
            </button>
            <button
              class="rounded-md bg-bg-tertiary px-2.5 py-1.5 text-xs text-text-secondary transition hover:text-text-primary"
              @click="importJson"
            >
              导入 .json
            </button>
          </div>
        </div>
      </div>
    </div>

    <!-- 分类自动配色 -->
    <div class="mb-8">
      <h2 class="mb-3 text-sm font-medium uppercase tracking-wide text-text-muted">
        分类自动配色
      </h2>
      <div class="rounded-lg border border-border bg-bg-secondary p-4">
        <p class="mb-3 text-xs text-text-muted">
          新建日程填入分类时，自动应用对应颜色
        </p>

        <!-- 已有规则 -->
        <ul v-if="categoryEntries.length" class="mb-3 space-y-1">
          <li
            v-for="[name, color] in categoryEntries"
            :key="name"
            class="group flex items-center gap-2 rounded px-2 py-1.5 text-sm hover:bg-bg-tertiary"
          >
            <span
              class="h-4 w-4 shrink-0 rounded-full"
              :style="{ backgroundColor: color }"
            />
            <span class="flex-1">{{ name }}</span>
            <div class="flex gap-0.5">
              <button
                v-for="c in EVENT_COLORS"
                :key="c"
                class="h-3.5 w-3.5 rounded-full transition"
                :class="color === c ? 'ring-1 ring-accent' : ''"
                :style="{ backgroundColor: c }"
                @click="onCategoryColorChange(name, c)"
              />
            </div>
            <button
              class="shrink-0 text-text-muted opacity-0 transition hover:text-danger group-hover:opacity-100"
              @click="deleteCategoryColor(name)"
            >
              ×
            </button>
          </li>
        </ul>

        <!-- 新增规则 -->
        <div class="flex items-center gap-2 border-t border-border pt-3">
          <input
            v-model="newCategoryName"
            type="text"
            placeholder="分类名"
            class="flex-1 rounded border border-border bg-bg-tertiary px-2 py-1 text-sm outline-none focus:border-accent"
            @keydown.enter="addCategoryColor"
          >
          <div class="flex gap-0.5">
            <button
              v-for="c in EVENT_COLORS"
              :key="c"
              class="h-4 w-4 rounded-full transition"
              :class="newCategoryColor === c ? 'ring-1 ring-accent' : ''"
              :style="{ backgroundColor: c }"
              @click="newCategoryColor = c"
            />
          </div>
          <button
            class="rounded-md bg-accent px-2 py-1 text-xs text-white hover:bg-accent-hover"
            @click="addCategoryColor"
          >
            添加
          </button>
        </div>
      </div>
    </div>

    <!-- 备份管理 -->
    <div class="mb-8">
      <h2 class="mb-3 text-sm font-medium uppercase tracking-wide text-text-muted">
        备份管理
      </h2>
      <div class="rounded-lg border border-border bg-bg-secondary p-4">
        <div class="mb-3 flex items-center justify-between">
          <span class="text-sm">已有备份（{{ backups.length }}）</span>
          <button
            class="rounded-md bg-accent px-3 py-1.5 text-xs font-medium text-white transition hover:bg-accent-hover"
            @click="onCreateBackup"
          >
            立即备份
          </button>
        </div>

        <div v-if="backups.length === 0" class="py-4 text-center text-sm text-text-muted">
          暂无备份，点击"立即备份"创建
        </div>

        <ul v-else class="max-h-48 space-y-1 overflow-y-auto">
          <li
            v-for="b in backups"
            :key="b.filename"
            class="group flex items-center gap-2 rounded px-2 py-1.5 text-sm hover:bg-bg-tertiary"
          >
            <span class="flex-1 truncate text-text-secondary">{{ b.filename }}</span>
            <span class="shrink-0 text-xs text-text-muted">{{ formatSize(b.sizeBytes) }}</span>
            <span class="shrink-0 text-xs text-text-muted">{{ formatDate(b.createdAt) }}</span>
            <button
              class="shrink-0 rounded px-2 py-0.5 text-xs text-accent hover:bg-accent/10"
              @click="onRestore(b.filename)"
            >
              恢复
            </button>
            <button
              class="shrink-0 rounded px-2 py-0.5 text-xs text-danger opacity-0 transition hover:bg-danger/10 group-hover:opacity-100"
              @click="onDelete(b.filename)"
            >
              删除
            </button>
          </li>
        </ul>
      </div>
    </div>

    <p class="text-center text-xs text-text-muted">
      richeng · 本地优先 · 数据存储于本机
    </p>
  </section>
</template>
