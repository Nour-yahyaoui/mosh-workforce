// npm install --prefix .cache/ui-tests playwright-core @sparticuz/chromium lucide-static
// node apps/desk/tests/ui-browser.mjs
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { createRequire } from 'node:module';
import { createFixture } from './ui-fixture.mjs';
import { verifyOrchestrationCards } from './orchestration-checks.mjs';
import { verifyProjectFolder } from './project-checks.mjs';
import { verifyConversation } from './conversation-checks.mjs';
import { verifyDiagrams } from './diagram-checks.mjs';
import { verifyPreviewNotice } from './preview-notice-checks.mjs';
import { verifyInstantSend, verifyLatestPrompt, verifyPromptPreference } from './instant-send-checks.mjs';
import { step, reportRouteLeaks } from './route-guard.mjs';
import { verifyStreamingExperience } from './streaming-checks.mjs';
import { verifyNeonUi } from './neon-ui-checks.mjs';
import { verifyWallUi } from './wall-ui-checks.mjs';
import { verifyHomeSpacing } from './home-spacing-checks.mjs';
import { verifyTierI18n } from './i18n-checks.mjs';
import { verifyMobileNavigation } from './mobile-nav-checks.mjs';
import { verifyThemeToggle } from './theme-toggle-checks.mjs';
import { verifyModelLabel } from './model-label-checks.mjs';
const require = createRequire(new URL('../../../.cache/ui-tests/package.json', import.meta.url));
const { chromium } = require('playwright-core');
const ChromiumModule = require('@sparticuz/chromium');
const Chromium = ChromiumModule.default || ChromiumModule;
// The sandbox has no system NSS libraries. Use the browser package's bundled
// runtime libraries on Linux; dependencies stay in ignored .cache/ and /tmp.
if (process.platform === 'linux' && ChromiumModule.inflate) {
  const archive = path.resolve(path.dirname(require.resolve('@sparticuz/chromium')), '../bin/al2023.tar.br');
  await ChromiumModule.inflate(archive);
  process.env.LD_LIBRARY_PATH = ['/tmp/al2023/lib', process.env.LD_LIBRARY_PATH].filter(Boolean).join(':');
}
const fixture = createFixture();
await new Promise((resolve) => fixture.server.listen(0, '127.0.0.1', resolve));
const base = `http://127.0.0.1:${fixture.server.address().port}`;
const browser = await chromium.launch({ executablePath: await Chromium.executablePath(), args: Chromium.args, headless: true });
const errors = [];
fs.mkdirSync('.cache/ui-screenshots', { recursive: true });
try {
  const page = await browser.newPage({ viewport: { width: 1568, height: 882 }, colorScheme: 'dark', reducedMotion: 'reduce' });
  page.on('pageerror', (error) => errors.push(error.message));
  await page.goto(base);
  await page.locator('#greeting-name').filter({ hasText: 'Nour' }).waitFor();
  await page.locator('#status-label').filter({ hasText: 'Online' }).waitFor();
  assert.equal(await page.locator('.sidebar .nav > button').count(), 3);
  assert.equal(await page.locator('.home-welcome').isVisible(), true);
  await verifyHomeSpacing(page, '.cache/ui-screenshots');
  assert.equal(await page.locator('html').getAttribute('data-theme'), 'dark');
  const ids = await page.locator('[id]').evaluateAll((elements) => elements.map((el) => el.id));
  assert.equal(new Set(ids).size, ids.length, 'duplicate element IDs');
  await page.addScriptTag({ path: require.resolve('axe-core/axe.min.js') });
  let audit = await page.evaluate(async () => (await axe.run(document, { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21aa'] } })).violations);
  assert.deepEqual(audit.map((issue) => ({ id: issue.id, nodes: issue.nodes.map((node) => node.target) })), []);
  await page.screenshot({ path: '.cache/ui-screenshots/home-dark.png' });

  await page.getByRole('button', { name: 'Settings', exact: true }).first().click();
  await page.locator('[data-theme-choice="light"]').click();
  await page.waitForFunction(() => getComputedStyle(document.body).backgroundColor === 'rgb(255, 255, 255)');
  audit = await page.evaluate(async () => (await axe.run(document, { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21aa'] } })).violations);
  assert.deepEqual(audit.map((issue) => ({ id: issue.id, nodes: issue.nodes.map((node) => node.target) })), []);
  await page.locator('.sidebar [data-home]').first().click();
  assert.equal(await page.locator('html').getAttribute('data-theme'), 'light');
  await page.screenshot({ path: '.cache/ui-screenshots/home-light.png' });
  await page.reload();
  assert.equal(await page.locator('html').getAttribute('data-theme'), 'light');
  await page.locator('#greeting-name').filter({ hasText: 'Nour' }).waitFor();

  // Tools and project actions lead to actual working utility views.
  await page.getByRole('button', { name: 'Run a tool', exact: true }).click();
  await page.locator('#tools-list .list-item').first().click();
  await page.locator('#tool-args').fill('{"text":"hello workspace"}');
  await page.getByRole('button', { name: 'Run tool', exact: true }).click();
  await page.locator('#tool-out').filter({ hasText: 'words' }).waitFor();
  await page.locator('.sidebar [data-home]').first().click();
  await page.getByRole('button', { name: 'Open project', exact: true }).click();
  // The workspace is a tree of chats, projects and files — not a flat list. A file is a row in a
  // folder, opened by clicking it, and its content lands in the code viewer beside the tree.
  const tree = page.locator('#files-list .file-tree').first();
  await tree.waitFor();
  assert.equal(await page.locator('#files-count').isVisible(), true, 'the tree says how many files');
  // Open the conversation, then the project inside it: a tree, two levels deep.
  const chatNode = page.locator('#files-list .tree-chat').first();
  if (!(await chatNode.evaluate((el) => el.classList.contains('is-open')))) await chatNode.click();
  const projectNode = page.locator('#files-list .tree-folder').first();
  if (!(await projectNode.evaluate((el) => el.classList.contains('is-open')))) await projectNode.click();
  // The file the fixture wrote, by name, rather than "whatever is first".
  const row = page.locator('#files-list .tree-open[data-open-file$="hello.html"]');
  // A page is not shown as source: it opens in the panel, and it runs there.
  await row.click();
  const panel = page.locator('#preview-panel');
  await panel.waitFor();
  assert.equal(await panel.isVisible(), true, 'a page opens in the preview panel');
  const frame = page.locator('#preview-panel iframe');
  await frame.waitFor();
  // A page is opened by URL, not by srcdoc: that is what lets its sibling CSS and JS load.
  const src = await frame.getAttribute('src');
  assert.match(src || '', /workspace-file\?key=workspace%3A/, 'the frame points at the file’s real URL');
  // The page is a real document in its own frame, so the assertion is on what it says.
  const rendered = page.frames().find((frame_) => frame_.url().includes('workspace-file'));
  await rendered.waitForSelector('h1');
  assert.match(await rendered.locator('h1').innerText(), /Hello from your workspace/,
    'the preview renders the file the tree lists');
  // The divider that sizes it is there, is announced, and can be driven from the keyboard.
  const grip = page.locator('#preview-resizer');
  assert.equal(await grip.isVisible(), true, 'the preview is resizable');
  assert.equal(await grip.getAttribute('role'), 'separator');
  const before = (await panel.boundingBox()).width;
  await grip.focus();
  await page.keyboard.press('ArrowLeft');
  const after = (await panel.boundingBox()).width;
  assert(after > before + 10, `the divider moved the panel (${before} → ${after})`);
  const remembered = await page.evaluate(() => Number(localStorage.getItem('mosh-desk-preview-width')));
  assert(Math.abs(remembered - after) <= 1, 'and the width is remembered');
  await page.keyboard.press('Escape');
  assert.equal(await panel.isVisible(), false, 'Escape closes the panel');
  // Anything that is not a page is read as text, in the reader beside the tree.
  const opened = await page.evaluate(() => { openAnyFile('workspace:notes.md'); return true; });
  assert.equal(opened, true);
  await page.locator('.file-code').filter({ hasText: 'Hello from your workspace' }).waitFor();
  // The open folder is remembered, so coming back to the tab does not collapse the tree.
  assert.equal(await page.evaluate(() => JSON.parse(localStorage.getItem('mosh-desk-open-folders') || '[]').length > 0), true);

  // Merely opening or dismissing the agent picker must never download anything.
  await page.locator('.sidebar [data-home]').first().click();
  await page.getByRole('button', { name: 'Create agent', exact: true }).click();
  assert.equal(await page.locator('#agent-picker').isVisible(), true);
  await page.keyboard.press('Escape');
  assert.equal(fixture.calls.filter((c) => c.path.endsWith('/install')).length, 0);
  await page.getByRole('button', { name: 'Create agent', exact: true }).click();
  await page.locator('#agent-choice').selectOption('coder');
  await page.getByRole('button', { name: 'Download agent', exact: true }).click();
  await page.locator('#desk-notice').filter({ hasText: 'Agent added' }).waitFor();
  assert.equal(fixture.calls.filter((c) => c.path.endsWith('/install')).length, 1);
  await page.screenshot({ path: '.cache/ui-screenshots/agents-light.png' });

  // Theme changes preserve the active page, unsent prompt and uploaded skills.
  await page.locator('.sidebar [data-home]').first().click();
  await page.locator('#chat-input').fill('Explain this idea');
  await page.locator('#skill-file-input').setInputFiles({ name: 'writing.md', mimeType: 'text/markdown', buffer: Buffer.from('Write clear answers.') });
  await page.locator('#pending-skills').filter({ hasText: 'writing.md' }).waitFor();
  await page.getByRole('button', { name: 'Settings', exact: true }).first().click();
  await page.locator('[data-theme-choice="dark"]').click();
  assert.equal(await page.locator('#view-settings').isVisible(), true);
  await page.locator('.sidebar [data-home]').first().click();
  assert.equal(await page.locator('#chat-input').inputValue(), 'Explain this idea');
  assert.equal(await page.locator('#pending-skills').isVisible(), true);
  await page.locator('#chat-input').press('Enter');
  await page.locator('#messages').filter({ hasText: 'Your workspace is ready' }).waitFor();
  assert.equal(await page.locator('.home-welcome').isVisible(), false);
  const composerMetrics = await page.locator('.composer').evaluate((el) => {
    const input = el.querySelector('textarea').getBoundingClientRect();
    const send = el.querySelector('#send-btn').getBoundingClientRect();
    return { height: input.height, below: send.top >= input.bottom, inputWidth: input.width, width: el.clientWidth };
  });
  assert(composerMetrics.height <= 48, 'conversation input starts compact');
  assert(!composerMetrics.below, 'send shares the compact input row');
  assert(composerMetrics.inputWidth > composerMetrics.width * .7, 'input keeps ample writing width');
  await page.screenshot({ path: '.cache/ui-screenshots/chat-dark.png' });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.evaluate(() => applyTheme('light'));
  await page.waitForFunction(() => getComputedStyle(document.body).backgroundColor === 'rgb(255, 255, 255)');
  const mobileComposer = await page.evaluate(() => {
    const input = document.querySelector('#chat-input').getBoundingClientRect();
    const composer = document.querySelector('.composer').getBoundingClientRect();
    const nav = document.querySelector('.bottom-nav').getBoundingClientRect();
    const bubble = getComputedStyle(document.querySelector('.msg.user .bubble'));
    return { height: input.height, visible: composer.bottom <= nav.top, color: bubble.color, background: bubble.backgroundColor };
  });
  assert(mobileComposer.height <= 48);
  assert(mobileComposer.visible, 'composer must remain above mobile navigation');
  // A prompt is a quiet note beside the answer, not an inverted block: in the light theme it is
  // dark text on a light surface, and its contrast lives in the tokens, not in a flipped card.
  assert.equal(mobileComposer.color, 'rgb(5, 5, 5)');
  assert.notEqual(mobileComposer.background, 'rgb(5, 5, 5)');
  await page.screenshot({ path: '.cache/ui-screenshots/chat-mobile-light.png' });
  await page.setViewportSize({ width: 1568, height: 882 });
  await page.evaluate(() => applyTheme('dark'));
  await page.locator('#mobile-list-btn').click();
  assert.equal(await page.locator('#chat-list').evaluate((el) => el.inert), false);
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('#chat-list').evaluate((el) => el.inert), true);
  await page.locator('.sidebar [data-home]').first().click();
  await page.locator('#mobile-list-btn').click();
  await page.locator('.chat-item').first().click();
  assert.equal(await page.locator('.home-welcome').isVisible(), false);

  await step('project folder', () => verifyProjectFolder(page));
  await step('orchestration cards', () => verifyOrchestrationCards(page));
  await step('conversation', () => verifyConversation(page, '.cache/ui-screenshots'));
  await step('instant send', () => verifyInstantSend(page));
  await step('latest prompt', () => verifyLatestPrompt(page));
  await step('diagrams', () => verifyDiagrams(page, '.cache/ui-screenshots'));
  await step('preview notice', () => verifyPreviewNotice(page));
  await step('streaming', () => verifyStreamingExperience(page, '.cache/ui-screenshots'));
  await step('neon', () => verifyNeonUi(page, '.cache/ui-screenshots'));
  await step('wall', () => verifyWallUi(page, '.cache/ui-screenshots'));
  await step('tier i18n', () => verifyTierI18n(page));
  await step('mobile navigation', () => verifyMobileNavigation(page, '.cache/ui-screenshots'));
  await step('theme toggle', () => verifyThemeToggle(page, '.cache/ui-screenshots'));
  await step('model label', () => verifyModelLabel(page));

  // Both mobile themes fit without horizontal overflow; controls remain usable.
  for (const width of [320, 390, 768]) {
    await page.setViewportSize({ width, height: 844 });
    await page.evaluate(() => goHome());
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, `overflow at ${width}`);
    assert.equal(await page.locator('#send-btn').isVisible(), true);
    await page.screenshot({ path: `.cache/ui-screenshots/mobile-${width}-dark.png` });
    if (width < 761) {
      await page.locator('.bottom-nav [data-tab="settings"]').click();
      await page.locator('[data-theme-choice="light"]').click();
      await page.locator('.bottom-nav [data-home]').click();
      await page.screenshot({ path: `.cache/ui-screenshots/mobile-${width}-light.png` });
      await page.evaluate(() => applyTheme('dark'));
    }
  }
  // All secondary views use the same theme tokens, not dark-only panels.
  await page.setViewportSize({ width: 1568, height: 882 });
  await page.addScriptTag({ path: require.resolve('axe-core/axe.min.js') });
  for (const theme of ['light', 'dark']) {
    await page.evaluate((value) => applyTheme(value), theme);
    const expected = theme === 'light' ? 'rgb(255, 255, 255)' : 'rgb(5, 5, 5)';
    await page.waitForFunction((value) => getComputedStyle(document.body).backgroundColor === value, expected);
    for (const view of ['agents', 'tools', 'files', 'activity', 'usage', 'settings']) {
      await page.evaluate((value) => switchTab(value), view);
      const issues = await page.evaluate(async () => (await axe.run(document, { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21aa'] } })).violations);
      assert.deepEqual(issues.map((issue) => ({ id: issue.id, nodes: issue.nodes.map((node) => node.target) })), [], `${theme} ${view}`);
      assert.equal(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), true, `${theme} ${view} overflow`);
    }
  }
  // Regression for the mobile deployed prototype: CSS only, no new TS.
  const legacy = await browser.newPage({ viewport: { width: 390, height: 844 } });
  const legacyCss = fs.readFileSync(new URL('../../../console/src/app/globals.css', import.meta.url), 'utf8');
  const contrast = (a, b) => {
    const luminance = (color) => {
      const rgb = color.match(/\d+/g).slice(0, 3).map((n) => Number(n) / 255).map((n) => n <= .04045 ? n / 12.92 : ((n + .055) / 1.055) ** 2.4);
      return rgb[0] * .2126 + rgb[1] * .7152 + rgb[2] * .0722;
    };
    const x = luminance(a), y = luminance(b);
    return (Math.max(x, y) + .05) / (Math.min(x, y) + .05);
  };
  for (const theme of ['light', 'dark']) {
    const tokens = theme === 'light' ? '--bg:#fff;--bg-2:#fcfcfc;--text:#050505;--surface:#fff;--surface-2:#f4f4f5;--muted:#52525b;--faint:#71717a;--border:#e5e5e7;--border-light:#bdbdc3;--accent:#050505;' : '--bg:#050505;--text:#fff;--surface:#0c0c0c;--border:#222;--border-light:#444;--accent:#fff;';
    await legacy.setContent(`<style>${legacyCss} :root{${tokens}}</style><div class="app"><main class="main"><section class="view active"><div class="chat-main" style="display:flex;flex-direction:column;min-height:0;flex:1"><div class="messages"><div class="msg user"><div class="bubble plain">Hi, this message should be easy to read.</div></div><div class="msg assistant"><div class="bubble">How can I help?</div></div></div><div class="composer" style="padding:12px 18px 16px"><textarea aria-label="Message" placeholder="Ask Mosh…"></textarea><div style="display:flex;flex-direction:column;gap:6px;align-items:stretch"><button class="btn ghost">Agent</button><button class="btn ghost">Tool</button><button class="btn">Send</button></div></div></div></section></main><nav class="bottom-nav"><button class="bottom-nav-item">Home</button><button class="bottom-nav-item">Chats</button></nav></div>`);
    const metrics = await legacy.evaluate(() => {
      const input = document.querySelector('.composer textarea').getBoundingClientRect();
      const composer = document.querySelector('.composer').getBoundingClientRect();
      const toolbar = document.querySelector('.composer > div').getBoundingClientRect();
      const bubble = getComputedStyle(document.querySelector('.msg.user .bubble'));
      return { input: input.width, width: composer.width, height: input.height, toolbarBelow: toolbar.top >= input.bottom, fg: bubble.color, bg: bubble.backgroundColor, bottom: composer.bottom, navTop: document.querySelector('.bottom-nav').getBoundingClientRect().top };
    });
    assert(metrics.height >= 96, `${theme}: input too short`);
    assert(metrics.input > metrics.width * .85, `${theme}: input squeezed`);
    assert(metrics.toolbarBelow, `${theme}: toolbar must not compete with writing width`);
    assert(contrast(metrics.fg, metrics.bg) >= 7, `${theme}: sent text contrast too low`);
    assert(metrics.bottom <= metrics.navTop, `${theme}: composer hidden behind mobile navigation`);
    await legacy.screenshot({ path: `.cache/ui-screenshots/legacy-composer-${theme}.png` });
  }
  await legacy.close();
  // System preference responds only when the user hasn't explicitly overridden it.
  await page.evaluate(() => applyTheme('system'));
  await page.emulateMedia({ colorScheme: 'light', reducedMotion: 'reduce' });
  await page.waitForFunction(() => document.documentElement.dataset.theme === 'light');
  await page.evaluate(() => applyTheme('dark'));
  await page.emulateMedia({ colorScheme: 'light' });
  assert.equal(await page.locator('html').getAttribute('data-theme'), 'dark');
  await step('prompt preference', () => verifyPromptPreference(page));
  assert.deepEqual(errors, []);
  reportRouteLeaks();
  console.log('PASS: desktop/mobile themes, accessibility, persistence, system preference, tools, files, skills, chat/history, agent approval, compact/growing composer geometry, safe Markdown, exact clipboard copies, reading scroll preservation, and legacy message contrast (7:1 minimum).');
} catch (error) {
  // Surface browser assertions in check annotations even when signed log storage
  // cannot be reached from a restricted developer environment.
  if (process.env.GITHUB_ACTIONS) console.error('::error::' + String(error.stack || error).slice(-6000).replaceAll('%','%25').replaceAll('\r','%0D').replaceAll('\n','%0A'));
  throw error;
} finally {
  await browser.close();
  await new Promise((resolve) => fixture.server.close(resolve));
}
