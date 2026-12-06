<script setup>
import { ref, onMounted, computed } from 'vue'
import { api } from '../api'

const tools = ref([])
const selected = ref(null)
const argsText = ref('')
const result = ref('')
const state = ref('') // 'idle' | 'running' | 'done' | 'error'

const SAMPLES = {
  text_stats: '{"text":"Mosh is a Rust-native AI workforce operating system."}',
  json_tool: '{"json":"{\\"name\\":\\"Mosh\\",\\"agents\\":[\\"support\\",\\"research\\\"]}","mode":"pretty"}',
  markdown_strip: '{"markdown":"# Mosh\\n\\n**One brain**, a *workforce*.\\n\\n## Layers\\n- Core\\n- Agents"}',
  slugify: '{"text":"Mosh — The AI Workforce OS!","sep":"-"}',
  case_convert: '{"text":"hello world from mosh","to":"snake"}',
  base64_codec: '{"data":"Hello Mosh","mode":"encode"}',
  url_codec: '{"data":"Mosh brain? q=1","mode":"encode"}',
  word_freq: '{"text":"the mosh brain the mosh workforce","top":3}',
  text_diff: '{"a":"one\\ntwo\\nthree","b":"one\\ntwo\\nfour"}',
  random_gen: '{"kind":"uuid"}',
}

async function load() {
  try {
    const r = await api.listTools()
    tools.value = r.tools || []
  } catch (e) {
    state.value = 'error'
    result.value = '⚠ ' + e.message
  }
}
onMounted(load)

function select(t) {
  selected.value = t
  result.value = ''
  state.value = 'idle'
  argsText.value = SAMPLES[t.id] || '{}'
}

async function run() {
  if (!selected.value) return
  let args
  try {
    args = JSON.parse(argsText.value || '{}')
  } catch (e) {
    result.value = '⚠ Invalid JSON: ' + e.message
    state.value = 'error'
    return
  }
  state.value = 'running'
  result.value = 'Running ' + selected.value.id + '…'
  try {
    const r = await api.runTool(selected.value.id, args)
    result.value = JSON.stringify(r.result, null, 2)
    state.value = 'done'
  } catch (e) {
    result.value = '⚠ ' + e.message
    state.value = 'error'
  }
}

function fillSample() {
  if (selected.value && SAMPLES[selected.value.id]) {
    argsText.value = SAMPLES[selected.value.id]
  }
}
</script>

<template>
  <div class="view active" style="padding: 0; display: flex">
    <div class="split" style="padding: 16px">
      <!-- tool list -->
      <div class="col">
        <h3 style="font-size: 11px; letter-spacing: 1.5px; color: var(--muted); text-transform: uppercase; margin-bottom: 10px">Tool ecosystem · {{ tools.length }}</h3>
        <div class="list">
          <button
            v-for="t in tools"
            :key="t.id"
            class="list-item"
            :class="{ active: selected?.id === t.id }"
            @click="select(t)"
          >
            <div class="li-head">
              <span class="li-name">{{ t.name }}</span>
              <span class="li-cat">{{ t.category }}</span>
            </div>
            <div class="li-desc">{{ t.description }}</div>
          </button>
        </div>
      </div>

      <!-- runner -->
      <div class="col">
        <div class="card" style="flex: 1; display: flex; flex-direction: column; min-height: 0">
          <div class="row" style="margin-bottom: 6px">
            <b style="font-size: 14px">{{ selected?.name || '—' }}</b>
            <span class="tag" v-if="selected">{{ selected.id }}</span>
            <span class="tag" v-if="state" style="margin-left: auto">{{ state }}</span>
          </div>
          <p style="font-size: 12px; color: var(--muted); margin-bottom: 10px">
            {{ selected?.description || 'Select a tool to see its parameters.' }}
          </p>

          <textarea
            v-model="argsText"
            :placeholder="selected ? 'Arguments as JSON' : 'Select a tool first'"
            style="font-family: var(--mono); font-size: 12px; min-height: 110px"
            :disabled="!selected"
          ></textarea>

          <div class="row" style="margin-top: 10px">
            <button class="btn" @click="run" :disabled="!selected || state === 'running'">Run tool</button>
            <button class="btn ghost" @click="fillSample" :disabled="!selected">Fill sample</button>
          </div>

          <div class="reply" :class="{ empty: !result, loading: state === 'running', error: state === 'error' }" style="margin-top: 10px">
            {{ result || (state === 'running' ? 'Running…' : 'The tool result will appear here.') }}
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
