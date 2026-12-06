<script setup>
import { ref, onMounted } from 'vue'
import { api } from '../api'

const files = ref([])
const selected = ref('')
const content = ref('')
const viewEl = ref(null)
const state = ref('idle') // idle | loading | done | error | binary

const KEYWORDS = new Set([
  'fn', 'let', 'mut', 'const', 'use', 'async', 'await', 'pub', 'struct', 'impl',
  'enum', 'match', 'if', 'else', 'for', 'while', 'return', 'true', 'false', 'null',
  'move', 'ref', 'self', 'crate', 'mod', 'where', 'as', 'in', 'break', 'continue',
  'static', 'trait', 'dyn',
])

function tokClass(w) {
  const t = w.trim()
  if (t === '') return ''
  if (/^["'`]/.test(t) || /["'`]$/.test(t)) return 'tok-str'
  if (/^\/\//.test(t) || /^#/.test(t) || /^\/\*/.test(t)) return 'tok-com'
  if (/^\d/.test(t)) return 'tok-num'
  if (KEYWORDS.has(t)) return 'tok-kw'
  if (/^[{}()\[\];,.:=+\-*/<>!?]+$/.test(t)) return 'tok-punct'
  return ''
}

async function load() {
  try {
    const r = await api.listFiles()
    files.value = r.files || []
  } catch (e) {
    state.value = 'error'
    content.value = '⚠ ' + e.message
  }
}
onMounted(load)

async function open(name) {
  selected.value = name
  content.value = ''
  state.value = 'loading'
  try {
    const r = await api.getFile(name)
    if (r.blob) {
      const url = URL.createObjectURL(r.blob)
      const a = document.createElement('a')
      a.href = url
      a.download = name
      a.click()
      URL.revokeObjectURL(url)
      state.value = 'binary'
      content.value = 'Downloaded ' + name + ' (' + r.blob.size + ' bytes).'
      return
    }
    content.value = r.content || ''
    state.value = 'done'
    streamInto(r.content)
  } catch (e) {
    content.value = '⚠ ' + e.message
    state.value = 'error'
  }
}

// Reveal the text word by word, highlighted, for a live feel without lag.
async function streamInto(text) {
  const el = viewEl.value
  if (!el) return
  el.textContent = ''
  const words = text.split(/(\s+)/)
  for (const w of words) {
    if (w === '') continue
    const span = document.createElement('span')
    span.className = 'word ' + tokClass(w)
    span.textContent = w
    el.appendChild(span)
    await new Promise((r) => setTimeout(r, 12))
  }
}
</script>

<template>
  <div class="view active" style="padding: 16px">
    <div class="split">
      <div class="col">
        <h3 style="font-size: 11px; letter-spacing: 1.5px; color: var(--muted); text-transform: uppercase; margin-bottom: 10px">Files · {{ files.length }}</h3>
        <div class="list">
          <button
            v-for="f in files"
            :key="f"
            class="list-item"
            :class="{ active: selected === f }"
            @click="open(f)"
          >
            <div class="li-head"><span class="li-name">{{ f }}</span></div>
          </button>
        </div>
      </div>

      <div class="col">
        <div class="card" style="flex: 1; display: flex; flex-direction: column; min-height: 0">
          <div class="row" style="margin-bottom: 10px">
            <b style="font-size: 14px">{{ selected || 'Display' }}</b>
            <span class="tag" v-if="state">{{ state }}</span>
          </div>
          <div
            class="reply"
            ref="viewEl"
            :class="{ empty: !content && state === 'idle' }"
            style="font-family: var(--mono); font-size: 13px; line-height: 1.7"
          >
            {{ !content && state === 'idle' ? 'Open a file to view it.' : '' }}
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.tok-kw { color: #c084fc; }
.tok-str { color: #86efac; }
.tok-com { color: #64748b; font-style: italic; }
.tok-num { color: #fbbf24; }
.tok-punct { color: #7dd3fc; }
.word { white-space: pre-wrap; }
</style>
