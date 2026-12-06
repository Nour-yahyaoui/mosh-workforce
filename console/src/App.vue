<script setup>
import { ref, computed, onMounted, onUnmounted, watch } from 'vue'
import { store, saveConfig } from './store'
import { api } from './api'

import ChatView from './components/ChatView.vue'
import AgentsView from './components/AgentsView.vue'
import ToolsView from './components/ToolsView.vue'
import FilesView from './components/FilesView.vue'
import ActivityView from './components/ActivityView.vue'
import SettingsView from './components/SettingsView.vue'

// Inline SVG icons (no external dependency).
const iconBrain =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5a3 3 0 0 0-3 3v8a3 3 0 0 0 3 3"/><path d="M12 5a3 3 0 0 1 3 3v8a3 3 0 0 1-3 3"/><path d="M9 8a3 3 0 0 0-3 3v3a3 3 0 0 0 3 3"/><path d="M15 8a3 3 0 0 1 3 3v3a3 3 0 0 1-3 3"/></svg>'
const iconChat =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 11.5a8.38 8.38 0 0 1-.9 3.8 8.5 8.5 0 0 1-7.6 4.7 8.38 8.38 0 0 1-3.8-.9L3 21l1.9-5.7a8.38 8.38 0 0 1-.9-3.8 8.5 8.5 0 0 1 4.7-7.6 8.38 8.38 0 0 1 3.8-.9h.5a8.48 8.48 0 0 1 8 8v.5z"/></svg>'
const iconUsers =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M17 21v-2a4 4 0 0 0-4-4H5a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M23 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/></svg>'
const iconWrench =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/></svg>'
const iconFile =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><path d="M14 2v6h6"/></svg>'
const iconActivity =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 12h-4l-3 9L9 3l-3 9H2"/></svg>'
const iconSettings =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>'
const iconRefresh =
  '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M23 4v6h-6"/><path d="M1 20v-6h6"/><path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"/></svg>'

const tabs = [
  { id: 'chat', label: 'Chat', icon: iconChat },
  { id: 'agents', label: 'Agents', icon: iconUsers },
  { id: 'tools', label: 'Tools', icon: iconWrench },
  { id: 'files', label: 'Files', icon: iconFile },
  { id: 'activity', label: 'Activity', icon: iconActivity },
  { id: 'settings', label: 'Settings', icon: iconSettings },
]

const active = ref('chat')
const checking = ref(false)
let pollTimer = null

const online = computed(() => (store.serverStatus ? store.serverStatus.ok : null))
const statusLabel = computed(() => {
  if (checking.value) return 'checking…'
  if (online.value === true) return 'connected'
  if (online.value === false) return 'offline'
  return 'not checked'
})

async function checkStatus() {
  checking.value = true
  try {
    const s = await api.health()
    store.serverStatus = { ok: true, health: s, at: Date.now() }
    store.lastCheck = Date.now()
  } catch (e) {
    store.serverStatus = { ok: false, error: e.message, at: Date.now() }
    store.lastCheck = Date.now()
  } finally {
    checking.value = false
  }
}

function onSettingsChanged() {
  saveConfig()
  checkStatus()
}

onMounted(() => {
  checkStatus()
  pollTimer = setInterval(checkStatus, 30000)
})
onUnmounted(() => {
  if (pollTimer) clearInterval(pollTimer)
})

watch(() => store.serverUrl, checkStatus)
</script>

<template>
  <div class="app">
    <aside class="sidebar">
      <div class="brand">
        <div class="logo" v-html="iconBrain"></div>
        <div>
          <h1>MOSH</h1>
          <small>CONSOLE</small>
        </div>
      </div>
      <div class="tagline">Local control interface for the Mosh server. Set a server URL and drive chat, agents, tools and files.</div>

      <nav class="nav">
        <button
          v-for="t in tabs"
          :key="t.id"
          class="nav-item"
          :class="{ active: active === t.id }"
          @click="active = t.id"
        >
          <span v-html="t.icon"></span>
          <span>{{ t.label }}</span>
        </button>
      </nav>

      <div class="foot">
        {{ store.serverUrl }}<br />user: {{ store.user || 'local' }}
      </div>
    </aside>

    <main class="main">
      <div class="topbar">
        <h2>{{ tabs.find((t) => t.id === active)?.label }}</h2>
        <div class="spacer"></div>
        <span class="pill" :class="{ online: online === true, offline: online === false }">
          <span class="dot"></span>
          {{ statusLabel }}
        </span>
        <button class="btn ghost" @click="checkStatus" :disabled="checking">
          <span v-html="iconRefresh"></span> Check
        </button>
      </div>

      <ChatView v-if="active === 'chat'" />
      <AgentsView v-else-if="active === 'agents'" />
      <ToolsView v-else-if="active === 'tools'" />
      <FilesView v-else-if="active === 'files'" />
      <ActivityView v-else-if="active === 'activity'" />
      <SettingsView v-else-if="active === 'settings'" @changed="onSettingsChanged" />
    </main>
  </div>
</template>
