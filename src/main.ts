import { createPinia } from 'pinia'
import { createApp } from 'vue'
import App from './App.vue'
import router from './router'
import { useSettingsStore } from './stores/settings'
import './styles/main.css'

const app = createApp(App)
app.use(createPinia())
app.use(router)

// 设置初始化（含主题）完成后再挂载，避免首屏闪烁
const settings = useSettingsStore()
settings.init().finally(() => app.mount('#app'))
