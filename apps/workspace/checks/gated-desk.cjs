// A desk with accounts turned on, for checking the signed-out surface.
//
// It mimics `apps/desk/src/auth.rs`: every `/api/desk/*` call is refused with
// `401 {"error":"Continue with GitHub","login_url":"/auth/login"}` until the request carries the
// session cookie that `/auth/callback` would have set. `/auth/login` redirects to a fake provider
// that bounces straight back to the callback, so the whole round trip can be driven in a browser.

const http = require('node:http')

const PORT = Number(process.env.MOCK_PORT || 3398)
const SESSION = 'a'.repeat(128)
const LOGIN = 'b'.repeat(128)

function json(res, status, body, headers = {}) {
  res.writeHead(status, { 'content-type': 'application/json', 'cache-control': 'no-store', ...headers })
  res.end(JSON.stringify(body))
}

const state = {
  brain_url: 'http://127.0.0.1:8080',
  token_set: false,
  user: 'nour',
  activity: [],
  usage: { chats_sent: 0, words_received: 0, integrations_proposed: 0, integrations_approved: 0, skills_uploaded: 0, agents_integrated: [], tools_integrated: [], scenario_tests: [], session_start: Date.now(), last_active: Date.now() },
  chats: [],
}

const server = http.createServer((req, res) => {
  const url = new URL(req.url, 'http://127.0.0.1')
  const path = url.pathname
  const cookie = req.headers.cookie || ''

  if (path === '/auth/login') {
    // The desk sets its pending-login cookie and sends the browser to the brain, carrying
    // `return_to` — which the real brain uses as the address the provider comes back to.
    const returnTo = url.searchParams.get('return_to') || `http://127.0.0.1:${PORT}/auth/callback`
    res.writeHead(302, {
      location: `http://127.0.0.1:${PORT}/provider?return_to=${encodeURIComponent(returnTo)}`,
      'set-cookie': `mosh_desk_login=${LOGIN}; Path=/; HttpOnly; SameSite=Lax; Max-Age=600`,
      'cache-control': 'no-store',
    })
    return res.end()
  }

  if (path === '/provider') {
    // The brain + GitHub, compressed into one hop: come back to whatever `return_to` named, which
    // is the whole point of the check — a surface in front of the desk must get its own callback.
    const back = url.searchParams.get('return_to') || `http://127.0.0.1:${PORT}/auth/callback`
    const next = new URL(back)
    next.searchParams.set('code', 'c'.repeat(64))
    next.searchParams.set('state', 'ok')
    res.writeHead(302, { location: next.toString() })
    return res.end()
  }

  if (path === '/auth/callback') {
    if (!cookie.includes('mosh_desk_login=')) {
      return json(res, 400, { error: 'This browser did not send the sign-in cookie.' })
    }
    res.writeHead(302, {
      location: '/',
      'set-cookie': [
        `mosh_desk_account=${SESSION}; Path=/; HttpOnly; SameSite=Lax; Max-Age=604800`,
        'mosh_desk_login=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0',
      ],
      'cache-control': 'no-store',
    })
    return res.end()
  }

  if (path === '/auth/logout') {
    res.writeHead(200, {
      'content-type': 'application/json',
      'set-cookie': 'mosh_desk_account=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0',
    })
    return res.end(JSON.stringify({ signed_out: true }))
  }

  if (path.startsWith('/api/desk/')) {
    if (!cookie.includes(`mosh_desk_account=${SESSION}`)) {
      return json(res, 401, { error: 'Continue with GitHub', login_url: '/auth/login' })
    }
    if (path === '/api/desk/state') {
      return json(res, 200, { state, local_agents: [], skills: [] })
    }
    if (path === '/api/desk/build') return json(res, 200, { version: '0.5.0', commit: 'abcdef1' })
    if (path === '/api/desk/workspace') return json(res, 200, { file_count: 0, chats: [] })
    if (path === '/api/desk/brain-health') return json(res, 200, { ok: true })

    // One build turn, so the signed-in screen can be checked with a run card on it.
    if (/^\/api\/desk\/chats\/[^/]+\/send$/.test(path)) {
      const now = Date.now()
      state.chats = [
        {
          id: 'chat-1',
          session_id: '',
          title: 'Olive oil landing page',
          updated_at: now,
          messages: [
            { id: 1, role: 'user', author: 'YOU', text: 'A landing page for an olive press in Sfax', status: 'done', ts: now - 3000, skills: [], run: null },
            {
              id: 2,
              role: 'assistant',
              author: 'MOSH BRAIN',
              text: 'The page is written.',
              status: 'done',
              ts: now - 2000,
              skills: [],
              run: {
                id: 'run-1', chat_id: 'chat-1', goal: 'A landing page for an olive press in Sfax',
                merge_strategy: 'sequential', stage: 'proposal', progress: 8,
                needs_download_permission: false, missing_agents: [], skills: [],
                memory_turns_count: 0, gateway_url: '/agents',
                agents: [
                  { id: 'ui_builder', name: 'UI Builder', role: 'designer', status: 'queued', output: '', model: 'coding' },
                  { id: 'coder', name: 'Coder', role: 'build', status: 'queued', output: '', model: 'coding' },
                ],
                artifacts: [], logs: [],
              },
            },
          ],
        },
      ]
      return json(res, 200, { kind: 'orchestrate', chat_id: 'chat-1', message_id: 2, run_id: 'run-1' })
    }
    if (/^\/api\/desk\/runs\/[^/]+\/execute$/.test(path)) {
      const run = state.chats[0]?.messages.find((m) => m.run)?.run
      if (!run) return json(res, 404, { error: 'no run' })
      run.stage = 'ready'
      run.progress = 100
      run.agents = run.agents.map((a) => ({ ...a, status: 'done', output: 'Wrote index.html.' }))
      run.artifacts = [{ name: 'index.html', lang: 'html', size: 1200, source_agent: 'ui_builder' }]
      return json(res, 200, { run })
    }
    if (/^\/api\/desk\/preview\//.test(path)) {
      res.writeHead(200, { 'content-type': 'text/html; charset=utf-8' })
      return res.end('<!doctype html><title>Olive</title><h1>Olive oil pressed in Sfax</h1>')
    }
    return json(res, 200, {})
  }

  json(res, 404, { error: 'no route' })
})

server.listen(PORT, '127.0.0.1', () => console.log(`gated mock desk on http://127.0.0.1:${PORT}`))
