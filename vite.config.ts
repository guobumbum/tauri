import process from 'node:process'
import { fileURLToPath, URL } from 'node:url'
import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import { defineConfig } from 'vite'

// Tauri 期望前端开发服务器固定端口，并使用 TAURI_ 前缀的环境变量
const host = process.env.TAURI_DEV_HOST

export default defineConfig(() => ({
  plugins: [vue(), tailwindcss()],

  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
    },
  },

  // Tauri 要求: 清屏关闭以保留 Rust 编译输出，端口固定避免反复重连
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: 'ws',
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      // 忽略 Rust 后端目录变化，避免触发前端 HMR
      ignored: ['**/src-tauri/**'],
    },
  },

  // Tauri 环境变量前缀
  envPrefix: ['VITE_', 'TAURI_ENV_*'],

  build: {
    // Tauri webview 目标为现代浏览器，可用 esbuild 高优化等级
    target:
      process.env.TAURI_ENV_PLATFORM === 'windows'
        ? 'chrome105'
        : 'safari13',
    minify: !process.env.TAURI_ENV_DEBUG ? ('esbuild' as const) : false,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
}))
