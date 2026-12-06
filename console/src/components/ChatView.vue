<script setup>
import { ref, nextTick } from 'vue'
import { streamChat } from '../api'

const messages = ref([])
const input = ref('')
const sending = ref(false)
const messagesEl = ref(null)

let _scrollQueued = false
function requestScroll() {
  if (_scrollQueued) return
  _scrollQueued = true
  requestAnimationFrame(() => {
    _scrollQueued = false
    if (messagesEl.value) messagesEl.value.scrollTop = messagesEl.value.scrollHeight
  })
}

function addMsg(role, text, streaming = false) {
  const el = { role, text, streaming, _active: null }
  messages.value.push(el)
  nextTick(requestScroll)
  return el
}

// Append a single word to a bubble, tracking the active word in O(1).
function appendWord(bubble, word, active) {
  if (bubble._active) bubble._active.classList.remove('active')
  const span = document.createElement('span')
  span.className = 'word' + (active ? ' active' : '')
  span.textContent = word
  bubble.el.appendChild(span)
  if (active) {
    bubble._active = span
    span.classList.add('active')
  }
  requestScroll()
}

async function send() {
  const msg = input.value.trim()
  if (!msg || sending.value) return
  input.value = ''
  sending.value = true

  addMsg('user', msg)
  const assistant = addMsg('assistant', '', true)

  await nextTick()
  const el = assistant.el
  el.classList.add('typing')
  el.innerHTML = '<span></span><span></span><span></span>'
  let started = false

  streamChat(msg, {
    onWord(word) {
      if (!started) {
        started = true
        el.classList.remove('typing')
        el.textContent = ''
      }
      appendWord(assistant, word, true)
    },
    onDone(full) {
      assistant.text = full
      sending.value = false
      el.classList.remove('typing')
    },
    onError(err) {
      if (!started) {
        el.classList.remove('typing')
        el.textContent = ''
      }
      appendWord(assistant, '⚠ ' + err, false)
      sending.value = false
    },
  })
}
</script>

<template>
  <div class="view active" style="padding: 0; display: flex; flex-direction: column">
    <div class="messages" ref="messagesEl" style="padding: 16px 18px">
      <div v-for="(m, i) in messages" :key="i" class="msg" :class="m.role">
        <div class="who">{{ m.role === 'user' ? 'YOU' : 'MOSH' }}</div>
        <div class="bubble" :ref="(el) => { if (el) m.el = el }">
          <span v-if="!m.streaming" style="white-space: pre-wrap">{{ m.text }}</span>
        </div>
      </div>
      <div v-if="!messages.length" class="reply empty" style="margin: auto">
        Ask the Mosh leader brain anything. Your conversation streams word by word.
      </div>
    </div>

    <div class="composer" style="padding: 12px 18px 16px">
      <textarea
        v-model="input"
        placeholder="Ask the Mosh brain anything…"
        @keydown.enter.exact.prevent="send"
      ></textarea>
      <button class="btn" @click="send" :disabled="sending || !input.trim()">Send</button>
    </div>
  </div>
</template>
