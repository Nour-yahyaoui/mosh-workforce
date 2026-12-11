// A stand-in for `mosh-desk`, for checking the workspace in a browser.
//
// It speaks the same JSON and the same SSE frames as `apps/desk`, including the awkward parts:
// `: keep-alive` comments between words, a terminal `done` event, a 403 for a cross-origin write,
// and a preview route that serves a page whose sibling stylesheet it must also serve.
//
// It is a test fixture, not a desk: nothing here touches a model, and the page it returns is fixed
// so a screenshot can be compared between runs.

const http = require('node:http')

const PORT = Number(process.env.MOCK_PORT || 3399)

const PAGE = (title) => `<!doctype html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${title}</title>
<style>
  :root{--paper:#f6f1e7;--ink:#1b1712;--gold:#a9803a}
  body{margin:0;font-family:ui-serif,Georgia,serif;background:var(--paper);color:var(--ink)}
  header{padding:28px 32px;border-bottom:1px solid #ddd2bd;display:flex;justify-content:space-between}
  main{max-width:680px;margin:0 auto;padding:56px 24px}
  h1{font-size:40px;line-height:1.1;margin:0 0 16px}
  p{line-height:1.6;color:#4a4136}
  .cta{display:inline-block;margin-top:24px;padding:10px 18px;background:var(--gold);color:#fff;text-decoration:none;border-radius:6px}
  footer{padding:32px;border-top:1px solid #ddd2bd;color:#7c7161;font-size:13px}
</style></head>
<body><header><strong>Zitouni</strong><nav>Press · Oil · Contact</nav></header>
<main><h1>Olive oil pressed in Sfax</h1>
<p>Cold-pressed from a single grove. The page exists so the preview panel has something real to frame.</p>
<a class="cta" href="#">Order a tin</a></main>
<footer>© 2026 Zitouni Olive Press</footer></body></html>`

const STYLES = 'body{font-family:Georgia}'

const now = Date.now()
let nextId = 100

// Start with one conversation already written.
//
// Not just for the looks: the checks assert on an existing transcript (a stored answer, its code
// block, its copy button) before they touch the composer. Seeding it here means a fresh CI run and
// a developer's third run in the same minute test the same thing. `MOCK_EMPTY=1` starts with
// nothing, which is how the empty state is checked.
const EMPTY = process.env.MOCK_EMPTY === '1'


const state = {
  runs: 0,
  brain_url: 'http://127.0.0.1:8080',
  token_set: false,
  user: 'local',
  activity: [
    { id: 1, ts: now - 5000, user: 'local', action: 'chat.send', target: 'chat-1', summary: 'first turn' },
  ],
  usage: {
    chats_sent: 3,
    words_received: 1204,
    integrations_proposed: 1,
    integrations_approved: 1,
    integrations_cancelled: 0,
    pipeline_steps: 7,
    gateway_calls: 4,
    skills_uploaded: 1,
    agents_integrated: [],
    tools_integrated: [],
    scenario_tests: [],
    session_start: now - 100000,
    last_active: now,
  },
  chats: EMPTY ? [] : [
    {
      id: 'chat-1',
      session_id: '',
      title: 'Olive oil landing page',
      updated_at: now,
      messages: [
        { id: 1, role: 'user', author: 'YOU', text: 'A landing page for an olive press in Sfax', status: 'done', ts: now - 4000, skills: [], run: null },
        { id: 2, role: 'assistant', author: 'MOSH BRAIN', text: FIXTURE_ANSWER(), status: 'done', ts: now - 3000, skills: [], run: null },
      ],
    },
  ],
}

function FIXTURE_ANSWER() {
  return [
    'The page is written. Three sections, one gold accent, a 2026 footer.',
    '',
    '```html',
    '<!doctype html><html><head><title>Zitouni Olive Press</title></head><body>',
    '<header>Zitouni</header><main><section>Oil</section></main></body></html>',
    '```',
    '',
    '| Decision | Why |',
    '| --- | --- |',
    '| Serif headings | It is a press, not a SaaS app |',
    '| One accent | Gold marks the action and nothing else |',
    '',
    'Open the preview to see it rendered.',
  ].join('\n')
}

const skills = [
  { id: 'skill-1', name: 'house-style.md', size: 412, content: 'Warm paper, ink, one gold.', uploaded_at: now },
]

function json(res, status, body) {
  const text = JSON.stringify(body)
  res.writeHead(status, { 'content-type': 'application/json', 'cache-control': 'no-store' })
  res.end(text)
}

function readBody(req) {
  return new Promise((resolve) => {
    let raw = ''
    req.on('data', (chunk) => (raw += chunk))
    req.on('end', () => {
      try {
        resolve(raw ? JSON.parse(raw) : {})
      } catch {
        resolve({})
      }
    })
  })
}

const server = http.createServer(async (req, res) => {
  const url = new URL(req.url, `http://127.0.0.1:${PORT}`)
  const path = url.pathname

  // The desk's own write gate, reproduced — `write_allowed` in `apps/desk/src/auth.rs`.
  //
  // It accepts exactly two shapes:
  //   1. `Origin` equal to the desk's own origin, or
  //   2. no `Origin` at all, plus `Sec-Fetch-Site: same-origin`
  //
  // This used to be a weaker rule of my own invention ("refuse a write that carries some other
  // Origin"), and it let a broken proxy through: sending `Origin: http://127.0.0.1:<port>` passed
  // here and was refused by the real desk, whose origin is `http://localhost:<port>` for a loopback
  // bind (`origin_for` in `apps/desk/src/boundary.rs`). A fixture that is easier to satisfy than
  // the thing it stands in for is worse than no fixture.
  const deskOrigin = `http://localhost:${PORT}`
  const origin = req.headers.origin
  const site = req.headers['sec-fetch-site']
  const write = !['GET', 'HEAD', 'OPTIONS'].includes(req.method)
  const writeAllowed = origin === deskOrigin || (origin === undefined && site === 'same-origin')
  if (write && !writeAllowed) {
    return json(res, 403, { error: 'Same-origin account request required' })
  }

  if (path === '/health') return json(res, 200, { service: 'mosh-desk', status: 'ok' })
  if (path === '/api/desk/build')
    return json(res, 200, { version: '0.5.0', version_name: 'fixture', commit: 'abc1234def', design: 'paper' })
  if (path === '/api/desk/state')
    return json(res, 200, { state, local_agents: agents(), skills })
  if (path === '/api/desk/brain-health') return json(res, 200, { ok: true })
  if (path === '/api/desk/workspace') return json(res, 200, tree())
  if (path === '/api/desk/skills' && req.method === 'GET') return json(res, 200, { skills })
  if (path === '/api/desk/chats' && req.method === 'POST') {
    const chat = { id: `chat-${++nextId}`, session_id: '', title: 'Untitled conversation', updated_at: Date.now(), messages: [] }
    state.chats.unshift(chat)
    return json(res, 200, chat)
  }
  if (/^\/api\/desk\/chats\/[^/]+$/.test(path) && req.method === 'DELETE') {
    const id = path.split('/').pop()
    state.chats = state.chats.filter((c) => c.id !== id)
    return json(res, 200, { ok: true })
  }

  if (/^\/api\/desk\/chats\/[^/]+\/send$/.test(path)) {
    const body = await readBody(req)
    // `/api/desk/chats/{id}/send` → ['', 'api', 'desk', 'chats', id, 'send']
    const id = path.split('/')[4]
    const chat = state.chats.find((c) => c.id === id)
    if (!chat) return json(res, 404, { error: 'chat not found' })
    const message = {
      id: ++nextId,
      role: 'user',
      author: 'YOU',
      text: body.message ?? '',
      status: 'done',
      ts: Date.now(),
      skills: [],
      run: null,
    }
    chat.messages.push(message)
    // "build" gets a run with a page; "plan" gets a streamed answer. That is the desk's own split,
    // and the workspace must handle both without being told which one it is looking at.
    if (body.mode === 'build') {
      const run = {
        // Distinct per build: two conversations both holding `run-1` made the execute route
        // ambiguous, which is how the handler below came to run the wrong card.
        id: `run-${++state.runs}`,
        chat_id: id,
        goal: body.message,
        merge_strategy: 'sequential',
        stage: 'proposal',
        progress: 8,
        needs_download_permission: false,
        missing_agents: [],
        skills: [],
        memory_turns_count: 2,
        gateway_url: '/agents',
        agents: [
          { id: 'ui_builder', name: 'UI & Frontend Crafter', role: 'Interface', task: 'build the page', installed_before: true, installed_now: false, status: 'pending', active_phase: '', mechanics: [], output: '' },
          { id: 'qa', name: 'QA & Tester', role: 'Quality', task: 'review it', installed_before: true, installed_now: false, status: 'pending', active_phase: '', mechanics: [], output: '' },
        ],
        logs: [{ id: 1, stage: 'plan', kind: 'info', text: 'two agents will run in sequence', ts: Date.now() }],
        artifacts: [],
        merged_summary: '',
        answered_agents: 0,
        unanswered_agents: 0,
        created_at: Date.now(),
      }
      chat.messages.push({
        id: ++nextId,
        role: 'assistant',
        author: 'MOSH-DESK · ORCHESTRATOR',
        text: '',
        status: 'done',
        ts: Date.now(),
        skills: [],
        run,
      })
      return json(res, 200, { mode: 'orchestrate', run, chat })
    }
    const assistant = {
      id: ++nextId,
      role: 'assistant',
      author: 'MOSH BRAIN',
      text: '',
      status: 'streaming',
      ts: Date.now(),
      skills: [],
      run: null,
    }
    chat.messages.push(assistant)
    return json(res, 200, { mode: 'chat', assistant_msg_id: assistant.id, chat })
  }

  if (/^\/api\/desk\/runs\/[^/]+\/execute$/.test(path)) {
    // Execute the run the URL names, in whichever chat holds it. The first version of this handler
    // always ran `chats[0]`, so a second conversation's card executed nothing and stayed
    // "Proposed" — which the browser check then reported as the UI failing to open a preview.
    const runId = path.split('/')[4]
    let run = null
    for (const chat of state.chats) {
      const found = chat.messages.find((m) => m.run?.id === runId)?.run
      if (found) {
        run = found
        break
      }
    }
    if (!run) return json(res, 404, { error: 'no run' })
    run.stage = 'ready'
    run.progress = 100
    run.answered_agents = 2
    run.agents = run.agents.map((a) => ({ ...a, status: 'done', output: 'Wrote index.html and styles.css.' }))
    run.artifacts = [
      { name: 'index.html', lang: 'html', size: 1840, source_agent: 'ui_builder' },
      { name: 'styles.css', lang: 'css', size: 320, source_agent: 'ui_builder' },
    ]
    run.logs.push({ id: 2, stage: 'merge', kind: 'info', text: 'one page, one stylesheet', ts: Date.now() })
    return json(res, 200, { run })
  }

  // The stream: words with keep-alive comments between them, exactly like the desk.
  if (/^\/api\/desk\/chats\/[^/]+\/stream$/.test(path)) {
    const body = await readBody(req)
    res.writeHead(200, {
      'content-type': 'text/event-stream',
      'cache-control': 'no-cache',
      'x-accel-buffering': 'no',
    })
    const words = FIXTURE_ANSWER().split(/(\s+)/)
    let i = 0
    const tick = setInterval(() => {
      if (i >= words.length) {
        clearInterval(tick)
        // Persist first, then say done — the order `apps/desk/src/routes/chat.rs` uses
        // (`update_chat_message` before the terminal event). The workspace refetches the moment it
        // sees `done`, so a mock that writes the text afterwards loses a race the real desk does
        // not have, and the check would fail on a fixture bug.
        const chat = state.chats.find((c) => c.id === path.split('/')[4])
        const message = chat?.messages.find((m) => m.id === body.assistant_msg_id)
        if (message) {
          message.text = FIXTURE_ANSWER()
          message.status = 'done'
        }
        res.write(`data: ${JSON.stringify({ type: 'done' })}\n\n`)
        res.end()
        return
      }
      if (i === 4) res.write(': keep-alive\n\n')
      res.write(`data: ${JSON.stringify({ type: 'word', word: words[i] })}\n\n`)
      i += 1
    }, 18)
    req.on('close', () => clearInterval(tick))
    return
  }

  if (path === '/api/desk/local-file') {
    const key = url.searchParams.get('key') || ''
    const name = key.split('/').pop()
    const chat = key.split('/')[0].replace('workspace:', '')
    if (name === 'index.html') {
      return json(res, 200, {
        name,
        content: PAGE('Zitouni Olive Press'),
        preview_url: `/api/desk/preview/${chat}/answer-1/index.html`,
      })
    }
    return json(res, 200, {
      name,
      content: STYLES,
      preview_url: `/api/desk/preview/${chat}/answer-1/styles.css`,
    })
  }

  if (/^\/api\/desk\/preview\//.test(path)) {
    const parts = path.replace('/api/desk/preview/', '').split('/')
    const file = parts[parts.length - 1]
    if (parts.includes('..')) return json(res, 404, { error: 'no' })
    const body = file === 'index.html' ? PAGE('Zitouni Olive Press') : STYLES
    const type = file.endsWith('.html') ? 'text/html; charset=utf-8' : 'text/css; charset=utf-8'
    res.writeHead(200, {
      'content-type': type,
      'x-frame-options': 'SAMEORIGIN',
      'content-security-policy': "default-src 'none'; style-src 'unsafe-inline'",
      'cache-control': 'no-store',
    })
    return res.end(body)
  }

  json(res, 404, { error: `no route for ${path}` })
})

function agents() {
  return [
    {
      manifest: {
        id: 'ui_builder',
        brain_id: 'ui_builder',
        name: 'UI & Frontend Crafter',
        role: 'Interface',
        version: '1.0.0',
        description: 'Builds pages.',
        gateway: '/agents',
        mechanics: [],
        system_mechanics: '',
      },
      installed: true,
      local_path: 'agents/ui_builder',
      github_source: '',
    },
  ]
}

function tree() {
  return {
    file_count: 2,
    chats: [
      {
        name: 'chat-1',
        updated_at: now,
        projects: [
          {
            name: 'answer-1',
            updated_at: now,
            files: [
              { name: 'index.html', key: 'workspace:chat-1/answer-1/index.html', lang: 'html', size: 1840 },
              { name: 'styles.css', key: 'workspace:chat-1/answer-1/styles.css', lang: 'css', size: 320 },
            ],
          },
        ],
        loose_files: [],
      },
    ],
  }
}

server.listen(PORT, '127.0.0.1', () => {
  console.log(`mock desk on http://127.0.0.1:${PORT}`)
})
