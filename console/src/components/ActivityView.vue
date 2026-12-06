<script setup>
import { ref, computed } from 'vue'
import { store, clearActivity, formatTs } from '../store'

const filter = ref('')

const rows = computed(() => {
  const f = filter.value.trim().toLowerCase()
  if (!f) return store.activity
  return store.activity.filter(
    (a) =>
      a.action.toLowerCase().includes(f) ||
      a.target.toLowerCase().includes(f) ||
      (a.summary && a.summary.toLowerCase().includes(f)) ||
      (a.user && a.user.toLowerCase().includes(f)),
  )
})

const counts = computed(() => {
  const c = {}
  for (const a of store.activity) c[a.action] = (c[a.action] || 0) + 1
  return Object.entries(c).sort((a, b) => b[1] - a[1])
})
</script>

<template>
  <div class="view active" style="padding: 16px; flex-direction: column">
    <div class="card" style="margin-bottom: 14px">
      <h3>Activity log · {{ store.activity.length }} entries</h3>
      <p style="font-size: 12px; color: var(--muted); margin-bottom: 12px">
        Every action you take against the server is recorded here with who did it and when. Today the
        actor is the configured user (defaults to <b>local</b>). When auth is wired in, the actor is
        taken from the authenticated session — this log and view keep working unchanged.
      </p>
      <div class="row">
        <input v-model="filter" placeholder="Filter by action, target, summary or user…" />
        <button class="btn danger" @click="clearActivity" style="white-space: nowrap">Clear log</button>
      </div>
    </div>

    <div class="card" style="margin-bottom: 14px">
      <h3>Action breakdown</h3>
      <div v-if="counts.length" class="row" style="flex-wrap: wrap; gap: 6px">
        <span v-for="[k, n] in counts" :key="k" class="tag" style="font-family: var(--mono)">{{ k }} · {{ n }}</span>
      </div>
      <p v-else style="font-size: 12px; color: var(--faint)">No actions recorded yet.</p>
    </div>

    <div class="table-wrap">
      <table class="act">
        <thead>
          <tr>
            <th>Time</th>
            <th>User</th>
            <th>Action</th>
            <th>Target</th>
            <th>Summary</th>
          </tr>
        </thead>
        <tbody>
          <tr v-for="a in rows" :key="a.id">
            <td class="ts">{{ formatTs(a.ts) }}</td>
            <td class="user">{{ a.user }}</td>
            <td class="action">{{ a.action }}</td>
            <td><span class="tag">{{ a.target }}</span></td>
            <td class="summary" :title="a.summary">{{ a.summary }}</td>
          </tr>
          <tr v-if="!rows.length">
            <td colspan="5" style="text-align: center; color: var(--faint); padding: 30px">
              No matching activity.
            </td>
          </tr>
        </tbody>
      </table>
    </div>
  </div>
</template>
