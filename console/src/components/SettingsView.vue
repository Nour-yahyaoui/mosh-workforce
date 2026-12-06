<script setup>
import { ref, onMounted } from 'vue'
import { store, saveConfig } from '../store'
import { api } from '../api'

const emit = defineEmits(['changed'])

const serverUrl = ref(store.serverUrl)
const token = ref(store.token)
const user = ref(store.user)
const testing = ref(false)
const testResult = ref(null)
const testError = ref('')

onMounted(() => {
  serverUrl.value = store.serverUrl
  token.value = store.token
  user.value = store.user
})

function apply() {
  store.serverUrl = serverUrl.value.trim() || 'http://localhost:8080'
  store.token = token.value.trim()
  store.user = user.value.trim() || 'local'
  saveConfig()
  emit('changed')
}

async function test() {
  testResult.value = null
  testError.value = ''
  testing.value = true
  // Save first so the test hits the configured URL / token.
  apply()
  try {
    const h = await api.health()
    const s = await api.status()
    testResult.value = {
      health: h,
      model: s.model,
      keys: s.keys,
      db: s.db,
      agents: s.agents,
    }
  } catch (e) {
    testError.value = e.message
  } finally {
    testing.value = false
  }
}
</script>

<template>
  <div class="view active" style="padding: 16px">
    <div style="max-width: 640px">
      <div class="card">
        <h3>Connection</h3>
        <div class="field">
          <label>Server URL</label>
          <input v-model="serverUrl" placeholder="http://localhost:8080" @keydown.enter="apply" />
          <span class="hint">The base URL of the running Mosh server. All API calls go here.</span>
        </div>
        <div class="row">
          <button class="btn" @click="apply">Save</button>
          <button class="btn ghost" @click="test" :disabled="testing">
            {{ testing ? 'Testing…' : 'Test connection' }}
          </button>
        </div>
      </div>

      <div class="card" style="margin-top: 14px">
        <h3>Identity &amp; Auth</h3>
        <div class="field">
          <label>Display user</label>
          <input v-model="user" placeholder="local" />
          <span class="hint">
            Recorded as the actor on every activity entry. Defaults to "local". Later, when auth is
            wired in, this is replaced by the authenticated user from the session — the activity log
            and view stay the same.
          </span>
        </div>
        <div class="field">
          <label>Auth token (optional)</label>
          <input v-model="token" type="password" placeholder="(not set)" />
          <span class="hint">
            Sent as an Authorization header on every request. Leave empty for now; populate it from
            the login response once auth is set up.
          </span>
        </div>
        <button class="btn" @click="apply">Save identity</button>
      </div>

      <div v-if="testError" class="card" style="margin-top: 14px; border-color: var(--danger)">
        <h3 style="color: var(--danger)">Connection failed</h3>
        <p style="color: var(--danger); font-size: 13px">{{ testError }}</p>
      </div>

      <div v-if="testResult" class="card" style="margin-top: 14px; border-color: var(--success)">
        <h3 style="color: var(--success)">Connected</h3>
        <div class="status-grid">
          <div class="stat"><div class="k">Status</div><div class="v">{{ testResult.health.status }}</div></div>
          <div class="stat"><div class="k">Model</div><div class="v">{{ testResult.model }}</div></div>
          <div class="stat"><div class="k">Keys</div><div class="v">{{ testResult.keys }}</div></div>
          <div class="stat"><div class="k">Database</div><div class="v">{{ testResult.db ? 'NeonDB' : 'in-memory' }}</div></div>
          <div class="stat"><div class="k">Support</div><div class="v">{{ testResult.agents.support.enabled ? 'ONLINE' : 'OFFLINE' }}</div></div>
          <div class="stat"><div class="k">Research</div><div class="v">{{ testResult.agents.research.enabled ? 'ONLINE' : 'OFFLINE' }}</div></div>
        </div>
      </div>
    </div>
  </div>
</template>
