// Browser-test fixture for the Rust-embedded UI. Not a replacement Rust server.
import fs from 'node:fs';
import path from 'node:path';
import http from 'node:http';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
// The i18n bundle ui.rs builds at runtime from crates/mosh-i18n. The fixture reads
// the same tables out of the source so the page under test carries the real
// catalogue — one line per ("key", "value") pair is what makes this parse possible.
export function readI18nBundle() {
  const source = fs.readFileSync(path.join(root, 'crates/mosh-i18n/src/catalogue.rs'), 'utf8');
  const table = (name) => {
    const match = source.match(new RegExp(`static ${name}: &\\[\\(&str, &str\\)\\] = &\\[([\\s\\S]*?)\\];`));
    if (!match) throw new Error(`Missing mosh-i18n table ${name}`);
    return Object.fromEntries([...match[1].matchAll(/\(\s*"([^"]+)"\s*,\s*"([^"]*)"\s*\)/g)].map((entry) => [entry[1], entry[2]]));
  };
  return {
    catalogue: { en: table('EN'), fr: table('FR'), ar: table('AR'), derja: table('DERJA') },
    direction: { en: 'ltr', fr: 'ltr', ar: 'rtl', derja: 'rtl' },
  };
}

export function renderEmbeddedUi() {
  const source = fs.readFileSync(path.join(root, 'apps/desk/src/ui.rs'), 'utf8');
  // Large UI assets live in `src/ui/` and are embedded with include_str!; the rest are
  // inline Rust string literals.
  const embedded = {
    HTML_TEMPLATE: 'apps/desk/src/ui/index.html',
    SCRIPT: 'apps/desk/src/ui/app.js',
    STYLE: 'apps/desk/src/ui/style.css',
    DIAGRAMS: 'apps/desk/src/ui/diagram.js',
  };
  const raw = (name) => {
    if (embedded[name]) return fs.readFileSync(path.join(root, embedded[name]), 'utf8');
    const match = source.match(new RegExp(`const ${name}: &str = r(#+)"([\\s\\S]*?)"\\1;`));
    if (!match) throw new Error(`Missing Rust string ${name}`);
    return match[2];
  };
  const custom = Object.fromEntries([...source.matchAll(/"([\w-]+)" => Some\(r#"([\s\S]*?)"#\)/g)].map((m) => [m[1], m[2]]));
  const icon = (name) => {
    if (custom[name]) return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${custom[name]}</svg>`;
    const location = path.join(root, '.cache/ui-tests/node_modules/lucide-static/icons', name + '.svg');
    // A missing icon used to render as nothing at all, which looked like a layout bug in the
    // screenshots rather than a missing dev dependency. Say so instead.
    if (!fs.existsSync(location)) throw new Error(`Icon "${name}" is not vendored: run npm install lucide-static in .cache/ui-tests`);
    return fs.readFileSync(location, 'utf8').replace(/<!--.*?-->/gs, '');
  };
  const list = source.match(/const ICONS_LIST:[\s\S]*?= &\[([\s\S]*?)\];/)[1];
  const icons = Object.fromEntries([...list.matchAll(/"([\w-]+)"/g)].map((m) => [m[1], icon(m[1])]));
  let html = raw('HTML_TEMPLATE').replaceAll('__UI_FINGERPRINT__', 'fixture-not-a-binary').replaceAll('__SOURCE_REVISION__', 'fixture-not-a-binary').replaceAll('__APP_VERSION__', 'fixture').replaceAll('__MARK__', raw('MARK')).replace('__STYLE__', raw('STYLE')).replace('__MARKDOWN_VENDOR__', () => fs.readFileSync(path.join(root, 'apps/desk/src/vendor/markdown-it-15.0.3.min.js'), 'utf8')).replace('__SCRIPT__', () => raw('SCRIPT')).replace('__OUTPUT_SCRIPT__', () => fs.readFileSync(path.join(root, 'apps/desk/src/ui/output.js'), 'utf8')).replace('__DIAGRAM_SCRIPT__', () => raw('DIAGRAMS')).replace('__MERMAID_LIB__', '/api/desk/vendor/mermaid-11.4.1.min.js').replace('__NEON_SCRIPT__', () => fs.readFileSync(path.join(root, 'apps/desk/src/neon_ui.js'), 'utf8')).replace('__WALL_SCRIPT__', () => fs.readFileSync(path.join(root, 'apps/desk/src/wall_ui.js'), 'utf8')).replace('__ICONS_JSON__', JSON.stringify(icons)).replace('__I18N_JSON__', () => JSON.stringify(readI18nBundle()));
  for (const m of source.matchAll(/\.replace\("(__IC_\w+__)", &ic(?:_or)?\("([\w-]+)"/g)) html = html.replaceAll(m[1], icon(m[2]));
  if (/__[A-Z_]+__/.test(html)) throw new Error('Unresolved template replacement');
  return html;
}

export function createFixture({ preview = false } = {}) {
  const state = { brain_url: 'http://mock-brain.invalid', user: 'Nour', token: '', activity: [], usage: {}, chats: [] };
  const agents = fs.readdirSync(path.join(root, 'registry/agents')).map((id) => ({ installed: false, manifest: JSON.parse(fs.readFileSync(path.join(root, 'registry/agents', id, 'manifest.json'))) }));
  const calls = [];
  let counter = 0;
  const server = http.createServer(async (req, res) => {
    const url = new URL(req.url, 'http://fixture.invalid');
    const route = url.pathname;
    const chunks = [];
    for await (const chunk of req) chunks.push(chunk);
    const body = chunks.length ? JSON.parse(Buffer.concat(chunks).toString()) : {};
    calls.push({ method: req.method, path: route, body });
    const json = (value, status = 200) => { res.writeHead(status, { 'Content-Type': 'application/json' }); res.end(JSON.stringify(value)); };
    if (route === '/') {
      let html = renderEmbeddedUi();
      // A page-level exception used to be invisible to the suite: the window was still there,
      // the globals were simply never defined. Record them so a check can fail on them.
      html = html.replace('</head>', '<script>window.__moshPageErrors=[];addEventListener("error",(e)=>window.__moshPageErrors.push(String(e.message)));</script></head>');
      if (preview) html = html.replace('</body>', '<div style="position:fixed;bottom:8px;right:12px;font:10px system-ui;color:#888;pointer-events:none;z-index:90">Design preview · sample data · no real agent execution</div></body>');
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' }); res.end(html); return;
    }
    // The diagram library is fetched from this path only when a reader presses Draw, so the
    // fixture serves the real vendored file: a test that passed against a stub would prove
    // nothing about whether Mermaid actually renders.
    if (route === '/api/desk/vendor/mermaid-11.4.1.min.js') {
      res.writeHead(200, { 'Content-Type': 'text/javascript; charset=utf-8' });
      res.end(fs.readFileSync(path.join(root, 'apps/desk/src/vendor/mermaid-11.4.1.min.js')));
      return;
    }
    if (route === '/api/desk/state') return json({ state, local_agents: agents, skills: [] });
    if (route === '/api/desk/brain-health') return json({ ok: !preview });
    if (route === '/api/desk/config') { Object.assign(state, body); return json({ ok: true, state }); }
    if (route === '/api/desk/brain-proxy/status') return json({ agents: {} });
    if (route === '/api/desk/brain-proxy/tools') return json({ tools: [{ id: 'text_stats', name: 'Text statistics', description: 'Count words and characters.', category: 'Text' }] });
    if (route.startsWith('/api/desk/brain-proxy/tools/')) return json({ result: { words: (body.text || '').split(/\s+/).length } });
    if (route === '/api/desk/all-files') return json({ files: ['workspace:hello.html'] });
    // The workspace tree, in the shape the desk serves it: a chat holds projects, a project holds
    // the files one answer produced. One file, so the tree is one chat down to one page.
    if (route === '/api/desk/workspace-file') {
      res.writeHead(200, { 'Content-Type': 'text/html; charset=utf-8' });
      res.end('<!doctype html><html><body><h1>Hello from your workspace</h1></body></html>');
      return;
    }
    if (route === '/api/desk/workspace') return json({
      file_count: 1,
      chats: [{
        name: 'landing-page',
        updated_at: '2026-01-01T10:00:00Z',
        loose_files: [],
        projects: [{
          name: 'preview-answer-1',
          updated_at: '2026-01-01T10:00:00Z',
          files: [{ name: 'hello.html', key: 'workspace:landing-page/preview-answer-1/hello.html', lang: 'html', size: 76 }],
        }],
      }],
    });
    if (route.endsWith('/workspace')) return json({ workspace: null });
    if (route === '/api/desk/local-file') {
      // A missing file is the ordinary 404 the panel has to handle; every other key returns a
      // small page so the preview path can be exercised without a disk.
      const key = url.searchParams.get('key') || '';
      if (key.includes('missing')) { res.writeHead(404, { 'Content-Type': 'application/json' }); res.end('{"error":"file not found"}'); return; }
      // A page carries the URL it runs at, which is how the panel opens it: real siblings, so a
      // stylesheet next to the page resolves instead of 404ing against the desk.
      return json({
        name: key.split('/').pop(),
        preview_url: `/api/desk/workspace-file?key=${encodeURIComponent(key)}`,
        content: '<!doctype html><html><body><h1>Hello from your workspace</h1></body></html>',
      });
    }
    if (route === '/api/desk/skills') return json({ id: `skill-${++counter}`, name: body.name, size: body.content.length });
    if (/\/local-agents\/[^/]+\/install$/.test(route)) {
      const agent = agents.find((a) => a.manifest.id === route.split('/').at(-2));
      if (agent) agent.installed = true;
      return json({ ok: true });
    }
    if (route === '/api/desk/chats' && req.method === 'POST') {
      const chat = { id: `chat-${++counter}`, title: 'New chat', messages: [], session_id: 'fixture-session' };
      state.chats.unshift(chat); return json(chat);
    }
    const chat = state.chats.find((c) => route.includes('/' + c.id + '/'));
    if (route.endsWith('/send') && chat) {
      chat.title = body.message;
      chat.messages.push({ id: ++counter, role: 'user', author: 'YOU', text: body.message, ts: Date.now() });
      const message = { id: ++counter, role: 'assistant', author: 'MOSH', text: '', status: 'streaming', ts: Date.now() };
      chat.messages.push(message);
      return json({ mode: 'chat', chat, assistant_msg_id: message.id });
    }
    if (route.endsWith('/stream') && chat) {
      const message = chat.messages.at(-1);
      message.text = 'Your workspace is ready. This is a browser-test response, not a live model answer.';
      message.status = 'done';
      res.writeHead(200, { 'Content-Type': 'text/event-stream' });
      // The model id rides on the done event, the way the brain sends it: a failover is
      // invisible to the person unless the answer says which model produced it.
      const done = { type: 'done', model: 'openai/gpt-oss-120b' };
      res.end(`data: ${JSON.stringify({ type: 'word', word: message.text })}\n\ndata: ${JSON.stringify(done)}\n\n`); return;
    }
    return json({ error: 'No test fixture for ' + route }, 404);
  });
  return { server, state, agents, calls };
}

if (process.argv.includes('--preview')) {
  const { server } = createFixture({ preview: true });
  server.listen(3000, '0.0.0.0', () => console.log('mosh-desk design preview on :3000 (sample data; no Rust server or real model)'));
}
