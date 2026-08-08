import type { RouteRecordRaw } from 'vue-router'
/**
 * 路由设计 —— 技术设计 5.1
 * 视图懒加载以减小首屏体积（技术设计 9.1）
 */
import { createRouter, createWebHistory } from 'vue-router'

export const routes: RouteRecordRaw[] = [
  { path: '/', redirect: '/today' },
  {
    path: '/today',
    name: 'today',
    component: () => import('@/views/TodayView.vue'),
    meta: { title: '今日' },
  },
  {
    path: '/day/:date?',
    name: 'day',
    component: () => import('@/views/DayView.vue'),
    meta: { title: '日' },
  },
  {
    path: '/week/:date?',
    name: 'week',
    component: () => import('@/views/WeekView.vue'),
    meta: { title: '周' },
  },
  {
    path: '/month/:date?',
    name: 'month',
    component: () => import('@/views/MonthView.vue'),
    meta: { title: '月' },
  },
  {
    path: '/todos',
    name: 'todos',
    component: () => import('@/views/TodoView.vue'),
    meta: { title: '待办' },
  },
  {
    path: '/agenda',
    name: 'agenda',
    component: () => import('@/views/AgendaView.vue'),
    meta: { title: '议程' },
  },
  {
    path: '/focus',
    name: 'focus',
    component: () => import('@/views/FocusView.vue'),
    meta: { title: '专注' },
  },
  {
    path: '/settings',
    name: 'settings',
    component: () => import('@/views/SettingsView.vue'),
    meta: { title: '设置' },
  },
]

const router = createRouter({
  history: createWebHistory(),
  routes,
})

export default router
