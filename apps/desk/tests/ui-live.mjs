// Exercise the compiled, listening Rust application—not a reconstructed template.
// Build first: cargo build --release -p mosh-desk
// Then: node apps/desk/tests/ui-live.mjs
import assert from 'node:assert/strict';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import { spawn, spawnSync, execFileSync } from 'node:child_process';
import { createRequire } from 'node:module';
import { fileURLToPath } from 'node:url';
import { verifyOrchestrationCards } from './orchestration-checks.mjs';
import { verifyProjectFolder } from './project-checks.mjs';
import { verifyConversation } from './conversation-checks.mjs';
import { verifyInstantSend, verifyLatestPrompt, verifyPromptPreference } from './instant-send-checks.mjs';
import { step, reportRouteLeaks } from './route-guard.mjs';
import { verifyStreamingExperience } from './streaming-checks.mjs';
import { verifyNeonUi } from './neon-ui-checks.mjs';
import { verifyWallUi } from './wall-ui-checks.mjs';
import { verifyHomeSpacing } from './home-spacing-checks.mjs';
import { verifyTierI18n } from './i18n-checks.mjs';
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../../..');
const require = createRequire(path.join(root, '.cache/ui-tests/package.json'));
const { chromium } = require('playwright-core');
const chromiumModule = require('@sparticuz/chromium');
const Chromium = chromiumModule.default || chromiumModule;
if (process.platform === 'linux' && chromiumModule.inflate) {
  await chromiumModule.inflate(path.resolve(path.dirname(require.resolve('@sparticuz/chromium')), '../bin/al2023.tar.br'));
  process.env.LD_LIBRARY_PATH = ['/tmp/al2023/lib', process.env.LD_LIBRARY_PATH].filter(Boolean).join(':');
}
const binary = path.resolve(process.env.MOSH_DESK_TEST_BINARY || path.join(root, 'target/release/mosh-desk'));
assert(fs.existsSync(binary), `Build the real Rust binary first: ${binary}`);
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'mosh-desk-live-ui-'));
const screenshots = path.join(root, '.cache/ui-live-screenshots');
fs.mkdirSync(screenshots, { recursive: true });
let desktop;
let mobile;
let browser;
let child;
let stderr = '';
const brain = http.createServer(async (req, res) => {
  for await (const _ of req) { /* consume test request */ }
  const json = (value) => { res.writeHead(200, { 'Content-Type': 'application/json' }); res.end(JSON.stringify(value)); };
  if (req.url === '/api/health') return json({ status: 'ok', test_model: true });
  if (req.url === '/api/sessions') return json({ session_id: 'test-brain-session' });
  if (req.url === '/api/orchestrate/plan') return json({ mode: 'chat', agents: [] });
  if (req.url === '/api/chat') {
    res.writeHead(200, { 'Content-Type': 'text/event-stream' });
    res.end('data: {"type":"word","word":"This response is from the offline test brain."}\n\ndata: {"type":"done"}\n\n');
    return;
  }
  return json({ agents: {}, tools: [], files: [] });
});
await new Promise((resolve) => brain.listen(0, '127.0.0.1', resolve));
const probe = http.createServer();
await new Promise((resolve) => probe.listen(0, '127.0.0.1', resolve));
const port = probe.address().port;
await new Promise((resolve) => probe.close(resolve));
const base = `http://127.0.0.1:${port}`;
const env = { ...process.env, MOSH_DESK_PORT: String(port), MOSH_BRAIN_URL: `http://127.0.0.1:${brain.address().port}`,
  MOSH_DESK_DATA_DIR: path.join(tmp, 'data'), MOSH_AGENTS_DIR: path.join(tmp, 'agents'), MOSH_REGISTRY_DIR: path.join(root, 'registry') };
const post = async (url, value) => {
  const response = await fetch(base + url, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(value) });
  assert(response.ok, `${url} HTTP ${response.status}`);
  return response.json();
};
try {
  const version = execFileSync(binary, ['--version'], { cwd: tmp, env, encoding: 'utf8' });
  assert(version.includes('monochrome-workspace-v2'), version);
  assert(!fs.existsSync(path.join(tmp, 'data')), '--version must not create runtime state');
  const exportedPath = path.join(tmp, 'compiled-ui.html');
  execFileSync(binary, ['--export-ui', exportedPath], { cwd: tmp, env });
  assert(!fs.existsSync(path.join(tmp, 'data')), '--export-ui must not create runtime state');
  const exported = fs.readFileSync(exportedPath, 'utf8');
  assert(exported.includes('data-ui-design="monochrome-workspace-v2"'));
  assert(!exported.includes('Local Rust workspace connected to'));
  assert(!exported.includes('#2dd4bf'));

  child = spawn(binary, [], { cwd: root, env, stdio: ['ignore', 'pipe', 'pipe'] });
  child.stderr.on('data', (data) => { stderr += data; });
  child.stdout.on('data', (data) => { stderr += data; });
  const deadline = Date.now() + 30000;
  let info;
  while (Date.now() < deadline) {
    if (child.exitCode !== null) throw new Error(`Rust app exited: ${stderr}`);
    try {
      const response = await fetch(base + '/api/desk/build');
      if (response.ok) { info = await response.json(); break; }
    } catch {}
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  assert(info, `Rust server failed to start: ${stderr}`);
  assert.equal(info.design, 'monochrome-workspace-v2');
  assert.match(info.ui_fingerprint, /^[0-9a-f]{16}$/);
  assert(version.includes(info.ui_fingerprint));
  const htmlResponse = await fetch(base);
  assert.equal(htmlResponse.headers.get('x-mosh-ui-design'), info.design);
  assert.equal(htmlResponse.headers.get('x-mosh-ui-fingerprint'), info.ui_fingerprint);
  assert(htmlResponse.headers.get('cache-control').includes('no-store'));
  assert.equal(await htmlResponse.text(), exported, 'HTTP / must serve the same UI exported by this executable');
  const health = await (await fetch(base + '/health')).json();
  assert.equal(health.build.ui_fingerprint, info.ui_fingerprint);

  // A second launch must not claim success while the first executable still owns
  // the port; it must give a clear restart instruction and leave the app intact.
  const duplicate = spawnSync(binary, [], { cwd: root, env, encoding: 'utf8', timeout: 10000 });
  assert.notEqual(duplicate.status, 0);
  assert(duplicate.stderr.includes('did NOT start'), duplicate.stderr);
  assert(duplicate.stderr.includes('Ctrl+C'), duplicate.stderr);
  assert.equal((await (await fetch(base + '/api/desk/build')).json()).ui_fingerprint, info.ui_fingerprint);
  await post('/api/desk/config', { user: 'Nour' });

  browser = await chromium.launch({ executablePath: await Chromium.executablePath(), args: Chromium.args, headless: true });
  desktop = await browser.newPage({ viewport: { width: 1568, height: 882 }, colorScheme: 'light', reducedMotion: 'reduce' });
  const errors = [];
  desktop.on('pageerror', (error) => errors.push(error.message));
  await desktop.goto(base);
  await desktop.locator('#greeting-name').filter({ hasText: 'Nour' }).waitFor();
  await desktop.locator('#status-label').filter({ hasText: 'Online' }).waitFor();
  assert.equal(await desktop.locator('html').getAttribute('data-ui-fingerprint'), info.ui_fingerprint);
  assert.equal(await desktop.locator('.sidebar .nav button').count(), 3);
  assert.equal(await desktop.locator('.chat-list').isVisible(), false);
  const getLayout = () => desktop.evaluate(() => {
    const rect = (selector) => {
      const box = document.querySelector(selector).getBoundingClientRect();
      return { x: box.x, y: box.y, width: box.width, height: box.height };
    };
    return { logo: rect('.hero-mark'), input: rect('.composer'), actions: rect('.quick-actions'), rail: rect('.sidebar') };
  });
  const initialLayout = await getLayout();
  assert(initialLayout.rail.width < 128, 'sidebar must remain a narrow icon rail');
  assert(initialLayout.input.width >= 780 && initialLayout.input.width <= 822, 'home composer uses a focused writing width');
  assert.equal(await desktop.locator('body').evaluate((el) => getComputedStyle(el).backgroundColor), 'rgb(255, 255, 255)');
  await desktop.screenshot({ path: path.join(screenshots, 'rust-home-light.png') });
  await desktop.getByRole('button', { name: 'Settings', exact: true }).first().click();
  await desktop.locator('.build-card').filter({ hasText: info.ui_fingerprint }).waitFor();
  await desktop.locator('[data-theme-choice="dark"]').click();
  await desktop.locator('.sidebar [data-home]').first().click();
  await desktop.locator('#chat-input').blur();
  assert.equal(await desktop.locator('body').evaluate((el) => getComputedStyle(el).backgroundColor), 'rgb(5, 5, 5)');
  assert.deepEqual(await getLayout(), initialLayout, 'both themes must use exactly the same geometry');
  await desktop.screenshot({ path: path.join(screenshots, 'rust-home-dark.png') });
  await verifyHomeSpacing(desktop, screenshots);
  await desktop.reload();
  assert.equal(await desktop.locator('html').getAttribute('data-theme'), 'dark');

  // Real skill storage, real session creation, real desk SSE forwarding and real
  // local persistence. Only the upstream language model is an offline test server.
  await desktop.locator('#skill-file-input').setInputFiles({ name: 'brand.md', mimeType: 'text/markdown', buffer: Buffer.from('Keep the workspace monochrome.') });
  await desktop.locator('#pending-skills').filter({ hasText: 'brand.md' }).waitFor();
  await desktop.locator('#pending-skills button').click(); // no skill-driven orchestration in this visual test
  await desktop.locator('#chat-input').fill('Hello');
  await desktop.locator('#chat-input').press('Enter');
  await desktop.locator('#messages').filter({ hasText: 'offline test brain' }).waitFor();
  await desktop.waitForFunction(() => !document.querySelector('#send-btn').disabled);
  const state = await (await fetch(base + '/api/desk/state')).json();
  assert.equal(state.state.chats[0].messages.at(-1).text, 'This response is from the offline test brain.');
  assert.equal(state.skills[0].name, 'brand.md');
  assert.equal(await desktop.locator('.home-welcome').isVisible(), false);

  await step('project folder', () => verifyProjectFolder(desktop));
  await step('orchestration cards', () => verifyOrchestrationCards(desktop, { dataDir: env.MOSH_DESK_DATA_DIR }));
  await step('conversation', () => verifyConversation(desktop, screenshots));
  await step('instant send', () => verifyInstantSend(desktop));
  await step('latest prompt', () => verifyLatestPrompt(desktop));
  await step('streaming', () => verifyStreamingExperience(desktop, screenshots));
  await step('neon', () => verifyNeonUi(desktop, screenshots));
  await step('wall', () => verifyWallUi(desktop, screenshots));
  await step('tier i18n', () => verifyTierI18n(desktop));

  await step('prompt preference', () => verifyPromptPreference(desktop));
  mobile = await browser.newPage({ viewport: { width: 390, height: 844 }, colorScheme: 'light', reducedMotion: 'reduce' });
  mobile.on('pageerror', (error) => errors.push(error.message));
  await mobile.goto(base);
  await mobile.locator('#greeting-name').filter({ hasText: 'Nour' }).waitFor();
  for (const theme of ['light', 'dark']) {
    await mobile.locator('.bottom-nav [data-tab="settings"]').click();
    await mobile.locator(`[data-theme-choice="${theme}"]`).click();
    await mobile.locator('.bottom-nav [data-home]').click();
    await mobile.locator('#chat-input').blur();
    assert.equal(await mobile.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true);
    await mobile.screenshot({ path: path.join(screenshots, `rust-mobile-${theme}.png`) });
  }
  assert.deepEqual(errors, []);
  reportRouteLeaks();
  console.log(`PASS: real Rust executable ${version.trim()}; HTTP/UI/export identity, no-cache headers, occupied-port warning, identical theme layouts, browser persistence, mobile screenshots, skill storage, chat forwarding, compact/full-height conversation layout, safe Markdown, clipboard copies, and scroll preservation.`);
} catch (error) {
  console.error('::error title=Rust workspace UI verification::' + String(error.stack || error).slice(-6000).replaceAll('%','%25').replaceAll('\r','%0D').replaceAll('\n','%0A'));
  console.error(stderr);
  throw error;
} finally {
  if (browser) await browser.close();
  if (child && child.exitCode === null) {
    child.kill('SIGTERM');
    await new Promise((resolve) => child.once('exit', resolve));
  }
  await new Promise((resolve) => brain.close(resolve));
  fs.rmSync(tmp, { recursive: true, force: true });
}
