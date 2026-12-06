<script setup>
import { ref, onMounted, computed } from 'vue'
import { api } from '../api'
import { store } from '../store'

const status = ref(null)
const agents = ref([])
const workforce = ref([])

// Support test
const supMsg = ref('')
const supReply = ref('')
const supState = ref('')
const supLoading = ref(false)

// Research
const resTopic = ref('')
const resFocus = ref('')
const resDepth = ref('standard')
const resReply = ref('')
const resState = ref('')
const resLoading = ref(false)

// Workforce
const wfActive = ref(null)
const wfInput = ref('')
const wfReply = ref('')
const wfState = ref('')
const wfLoading = ref(false)

const SAMPLES = {
  coder: 'Write a Rust function that reverses a string by chars.',
  qa: 'Review this logic for bugs: loop from i=0 to len, push arr[i] to out, then pop.',
  analyst: 'Analyze these quarterly sales figures and name the top trend.',
  writer: 'Write a short, punchy product update announcing the Mosh workforce.',
  summarizer: 'Summarize in three bullets: Mosh is a Rust AI workforce OS that coordinates specialized agents.',
  translator: 'Translate "The Mosh brain coordinates a growing workforce" into French.',
  explainer: 'Explain how an AI agent workforce works, simply.',
  operator: 'Break down "prepare a weekly status report" into steps and execute the outline.',
  security: 'Audit this snippet for vulnerabilities: let cmd = format!("run {}", user_input); system(cmd).',
  docs: 'Extract the key points from: Mosh is a Rust-native AI workforce operating system.',
}

async function load() {
  try {
    const [s, a] = await Promise.all([api.status(), api.listAgents()])
    status.value = s
    // agents is [support, research, {workforce:[...]}]
    agents.value = a.agents
    workforce.value = (a.agents.find((x) => x.workforce)?.workforce || [])
  } catch (e) {
    status.value = { error: e.message }
  }
}
onMounted(load)

async function testSupport() {
  const msg = supMsg.value.trim()
  if (!msg) return
  supLoading.value = true
  supReply.value = ''
  supState.value = 'Thinking…'
  try {
    const r = await api.testSupport(msg)
    supReply.value = r.reply
    if (r.sent === true) supState.value = 'Sent to ' + r.wa_id + ' via WhatsApp'
    else if (r.sent === false) supState.value = 'Reply generated, sending failed'
    else supState.value = 'Reply generated (test mode)'
  } catch (e) {
    supReply.value = '⚠ ' + e.message
    supState.value = 'error'
  } finally {
    supLoading.value = false
  }
}

async function runResearch() {
  const topic = resTopic.value.trim()
  if (!topic) return
  resLoading.value = true
  resReply.value = ''
  resState.value = 'Compiling report…'
  try {
    const r = await api.runResearch(topic, resFocus.value.trim(), resDepth.value)
    resReply.value = r.report
    resState.value = 'done'
  } catch (e) {
    resReply.value = '⚠ ' + e.message
    resState.value = 'error'
  } finally {
    resLoading.value = false
  }
}

function selectWf(a) {
  wfActive.value = a
  wfReply.value = ''
  wfState.value = ''
}

async function runWf() {
  if (!wfActive.value) return
  const input = wfInput.value.trim()
  if (!input) return
  wfLoading.value = true
  wfReply.value = ''
  wfState.value = wfActive.value.name + ' is working…'
  try {
    const r = await api.runAgent(wfActive.value.id, input)
    wfReply.value = r.reply
    wfState.value = 'done'
  } catch (e) {
    wfReply.value = '⚠ ' + e.message
    wfState.value = 'error'
  } finally {
    wfLoading.value = false
  }
}

function fillSample() {
  if (wfActive.value && SAMPLES[wfActive.value.id]) {
    wfInput.value = SAMPLES[wfActive.value.id]
  }
}

const supportOn = computed(() => status.value?.agents?.support?.enabled)
const researchOn = computed(() => status.value?.agents?.research?.enabled)
</script>

<template>
  <div class="view active" style="overflow-y: auto">
    <div class="split">
      <!-- left: status + workforce -->
      <div class="col">
        <div class="card">
          <h3>Agent status</h3>
          <div class="status-grid">
            <div class="stat"><div class="k">Support</div><div class="v" :style="{ color: supportOn ? 'var(--success)' : 'var(--danger)' }">{{ supportOn ? 'ONLINE' : 'OFFLINE' }}</div></div>
            <div class="stat"><div class="k">Research</div><div class="v" :style="{ color: researchOn ? 'var(--success)' : 'var(--danger)' }">{{ researchOn ? 'ONLINE' : 'OFFLINE' }}</div></div>
            <div class="stat"><div class="k">Conversations</div><div class="v">{{ status?.agents?.support?.conversations ?? '—' }}</div></div>
            <div class="stat"><div class="k">Research queries</div><div class="v">{{ status?.agents?.research?.queries ?? '—' }}</div></div>
          </div>
        </div>

        <div class="card" style="margin-top: 14px; flex: 1; display: flex; flex-direction: column; min-height: 0">
          <h3>Full workforce · {{ workforce.length }} agents</h3>
          <div class="grid">
            <button
              v-for="a in workforce"
              :key="a.id"
              class="wf-card"
              :class="{ active: wfActive?.id === a.id }"
              @click="selectWf(a)"
            >
              <div class="wf-name">{{ a.name }}</div>
              <div class="wf-role">{{ a.role }}</div>
              <div class="wf-desc">{{ a.description }}</div>
            </button>
          </div>

          <div v-if="wfActive" style="margin-top: 12px; display: flex; flex-direction: column; gap: 8px">
            <div class="row">
              <b style="font-size: 14px">{{ wfActive.name }}</b>
              <span class="tag">{{ wfActive.id }}</span>
              <span class="tag" :class="{ }" style="margin-left: auto">{{ wfState }}</span>
            </div>
            <textarea v-model="wfInput" :placeholder="'Type a task for ' + wfActive.name + '…'" style="min-height: 70px"></textarea>
            <div class="row">
              <button class="btn" @click="runWf" :disabled="wfLoading">Run agent</button>
              <button class="btn ghost" @click="fillSample">Fill sample</button>
            </div>
          </div>
        </div>
      </div>

      <!-- right: testers -->
      <div class="col">
        <div class="card">
          <h3>Support agent test</h3>
          <textarea v-model="supMsg" placeholder="Type a customer message to test the support agent…" style="margin-bottom: 8px"></textarea>
          <div class="row">
            <button class="btn" @click="testSupport" :disabled="supLoading || !supMsg.trim()">
              {{ supLoading ? 'Generating…' : 'Generate reply' }}
            </button>
            <span v-if="supState" class="tag">{{ supState }}</span>
          </div>
          <div class="reply" :class="{ empty: !supReply, loading: supLoading && !supReply, error: supState === 'error' }" style="margin-top: 10px; min-height: 90px">
            {{ supReply || (supLoading ? 'The agent is thinking…' : 'The agent’s reply will appear here.') }}
          </div>
        </div>

        <div class="card" style="margin-top: 14px; flex: 1; display: flex; flex-direction: column; min-height: 0">
          <h3>Research agent</h3>
          <input v-model="resTopic" placeholder="Topic or question to research…" />
          <div class="row" style="margin-top: 8px">
            <input v-model="resFocus" placeholder="Focus (optional)" />
            <select v-model="resDepth" style="width: auto">
              <option value="brief">Brief</option>
              <option value="standard">Standard</option>
              <option value="deep">Deep</option>
            </select>
          </div>
          <div class="row" style="margin-top: 8px">
            <button class="btn" @click="runResearch" :disabled="resLoading || !resTopic.trim()">
              {{ resLoading ? 'Researching…' : 'Research' }}
            </button>
            <span v-if="resState" class="tag">{{ resState }}</span>
          </div>
          <div class="reply" :class="{ empty: !resReply, loading: resLoading && !resReply, error: resState === 'error' }" style="margin-top: 10px">
            {{ resReply || (resLoading ? 'The research agent is compiling a report…' : 'The research report will appear here.') }}
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
