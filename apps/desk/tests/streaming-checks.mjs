// Presentation/protocol regressions shared by fixture and compiled-app browser runs.
import assert from 'node:assert/strict';
import { takeRoute } from './route-guard.mjs';
export async function verifyStreamingExperience(page, directory) {
  await page.setViewportSize({ width: 1568, height: 882 });
  const title = 'A complete conversation title that wraps in the left history panel rather than stealing height above the transcript';
  await page.evaluate((title) => {
    window.__streamOriginal = { chats: STATE.chats, activeChatId: STATE.activeChatId, speed: streamSpeed };
    STATE.chats = [{ id: 'stream-ui-test', title, messages: [
      { id: 9101, role: 'user', author: 'You', text: 'Build something readable.', ts: Date.now() },
      { id: 9102, role: 'assistant', author: 'Mosh', text: '', status: 'streaming', ts: Date.now() },
    ] }];
    STATE.activeChatId = 'stream-ui-test';
    switchTab('chat');
    renderChatList();
    renderActiveChat();
    window.__stableUserNode = document.querySelector('#msg-9101');
  }, title);
  assert.equal(await page.locator('.chat-main .chat-header, .topbar .history-trigger').count(), 0);
  assert.equal(await page.locator('.sidebar #mobile-list-btn').count(), 1);
  const geometry = await page.evaluate(() => {
    const box = document.querySelector('#messages').getBoundingClientRect();
    return { top: box.top, bottom: box.bottom, height: box.height, viewport: innerHeight };
  });
  assert.equal(geometry.top, 0, 'transcript starts at the top edge; no reserved header rows');
  assert(geometry.height > geometry.viewport * .80, JSON.stringify(geometry));
  assert.equal(await page.locator('#stream-toolbar').isVisible(),true,'working status remains visible while awaiting content');
  assert.equal(await page.locator('.work-skeleton').count(),1);
  await page.locator('#mobile-list-btn').click();
  await page.locator('#chat-header-title').filter({ hasText: title }).waitFor();
  assert.equal(await page.locator('#chat-header-title').evaluate((el) => getComputedStyle(el).whiteSpace), 'normal');
  assert.equal(await page.locator('#chat-list').evaluate((el) => el.inert), false);
  await page.waitForTimeout(250);
  assert.equal(await page.locator('#chat-list').evaluate((el) => el.getBoundingClientRect().left), await page.locator('.sidebar').evaluate((el) => el.getBoundingClientRect().right), 'opening the panel cannot horizontally scroll the app');
  await page.screenshot({ path: `${directory}/history-title-desktop.png` });
  await page.keyboard.press('Escape');
  assert.equal(await page.evaluate(() => document.activeElement.id), 'mobile-list-btn');
  await page.setViewportSize({ width: 390, height: 844 });
  await page.locator('#mobile-history-btn').click();
  assert.equal(await page.locator('#chat-list').evaluate((el) => el.inert), false);
  await page.screenshot({ path: `${directory}/history-title-mobile.png` });
  await page.keyboard.press('Escape');
  assert.equal(await page.evaluate(() => document.activeElement.id), 'mobile-history-btn');
  await page.setViewportSize({ width: 1568, height: 882 });

  // Health refresh is a real action, not a pretend dropdown. A pending refresh
  // keeps its previous label/width, ignores duplicate requests and handles HTTP errors.
  await page.waitForFunction(() => !healthCheckPending);
  let checks = 0;
  let online = false;
  let status = 200;
  const releaseHealth = await takeRoute(page, '**/api/desk/brain-health', async (route) => {
    checks++;
    await new Promise((resolve) => setTimeout(resolve, 200));
    await route.fulfill({ status, contentType: 'application/json', body: JSON.stringify({ ok: online }) });
  });
  // The connection is a dot, and the word it stands for is announced rather than printed: a
  // top bar with one control per fact was a top bar that said "Offline" louder than it said
  // anything the person could act on.
  const dotWidth = await page.locator('#status-pill').evaluate((el) => el.getBoundingClientRect().width);
  const oldLabel = await page.locator('#status-pill').getAttribute('aria-label');
  await page.evaluate(() => { checkBrainHealth(); checkBrainHealth(); });
  assert.equal(await page.locator('#status-pill').getAttribute('aria-label'), oldLabel);
  await page.waitForFunction(() => !healthCheckPending);
  assert.equal(checks, 1);
  assert.equal(await page.locator('#status-label').textContent(), 'Offline');
  assert.equal(await page.locator('#status-pill').getAttribute('data-state'), 'offline');
  assert.equal(await page.locator('#status-pill').evaluate((el) => el.getBoundingClientRect().width), dotWidth);
  online = true;
  await page.evaluate(() => checkBrainHealth());
  assert.equal(await page.locator('#status-label').textContent(), 'Online');
  assert.equal(await page.locator('#status-pill').getAttribute('data-state'), 'online');
  assert.equal(await page.locator('#status-pill').getAttribute('aria-label'), 'Brain connected. Check again');
  status = 500;
  await page.evaluate(() => checkBrainHealth());
  assert.equal(await page.locator('#status-label').textContent(), 'Offline', 'HTTP failure cannot report Online from its JSON');
  status = 200;
  await page.evaluate(() => checkBrainHealth());
  // A dot is not a button label: it has to be at least a comfortable target, and the state it
  // reports must reach a screen reader, because colour alone is not a status.
  const dot = await page.evaluate(() => {
    const button = document.querySelector('#status-pill');
    const box = button.getBoundingClientRect();
    const marker = button.querySelector('.dot').getBoundingClientRect();
    return {
      width: box.width, height: box.height,
      centred: Math.abs((marker.y + marker.height / 2) - (box.y + box.height / 2)) < 1,
      announcement: button.querySelector('#status-label')?.textContent,
      live: button.querySelector('#status-label')?.getAttribute('aria-live'),
    };
  });
  assert(dot.width >= 44 && dot.height >= 44, `status target ${JSON.stringify(dot)}`);
  assert(dot.centred, 'the dot sits in the middle of its target');
  assert.equal(dot.announcement, 'Online');
  assert.equal(dot.live, 'polite', 'a connection change is announced without interrupting');
  await releaseHealth();

  // Simulate a single large provider delta. Transport can finish immediately,
  // but presentation must visibly progress instead of replacing the full answer.
  const text = '# A calmer response\n\n' + 'مرحبا 🌍 café — read at your own pace. '.repeat(50) + '\n\n```rust\nfn main() { println!("hello"); }\n```\n';
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  const releaseStream = await takeRoute(page, '**/api/desk/chats/stream-ui-test/stream', (route) => route.fulfill({
    contentType: 'text/event-stream',
    body: `: heartbeat\r\n\r\ndata: ${JSON.stringify({ type: 'word', word: text })}\r\n\r\ndata: {"type":"done"}`,
  }));
  await page.evaluate(() => {
    streamSpeed = 'calm';
    window.__streamDone = false;
    window.__streamPromise = streamDirectBrainChat('stream-ui-test', 9102, 'test', []).then(() => { window.__streamDone = true; });
  });
  await page.waitForFunction(() => liveStreams.size === 1 && [...liveStreams.values()][0].visible.length > 0);
  const early = await page.evaluate(() => ({ visible: [...liveStreams.values()][0].visible.length, received: STATE.chats[0].messages[1].text.length, done: window.__streamDone }));
  assert(early.visible > 0 && early.visible < early.received && !early.done, JSON.stringify(early));
  assert.equal(early.received, text.length, 'buffering must not slow or truncate network ingestion');
  assert.equal(await page.evaluate(() => document.querySelector('#msg-9101') === window.__stableUserNode), true, 'earlier messages must not be replaced per tick');
  await page.locator('#msg-9102 .md p').waitFor();
  await page.evaluate(() => {
    const paragraph = document.querySelector('#msg-9102 .md p');
    window.__selectedParagraph = paragraph;
    const range = document.createRange();
    range.selectNodeContents(paragraph);
    const selection = getSelection(); selection.removeAllRanges(); selection.addRange(range);
  });
  await page.waitForTimeout(100);
  assert.equal(await page.evaluate(() => document.querySelector('#msg-9102 .md p') === window.__selectedParagraph), true, 'selection must survive incoming chunks');
  await page.evaluate(() => getSelection().removeAllRanges());
  await page.locator('#stream-status').filter({ hasText: 'Finishing reply' }).waitFor();
  await page.screenshot({ path: `${directory}/paced-reply-desktop.png` });
  await page.locator('#reveal-now-btn').click();
  await page.waitForFunction(() => window.__streamDone);
  assert.equal(await page.evaluate(() => STATE.chats[0].messages[1].text), text);
  assert.equal(await page.locator('#msg-9102 pre code').textContent(), 'fn main() { println!("hello"); }\n');
  assert.equal(await page.locator('#stream-toolbar').getAttribute('data-state'),'done');
  assert.match(await page.locator('#stream-status').textContent(),/✓ Step complete/);
  assert.equal(await page.locator('#msg-9102').getAttribute('aria-busy'), 'false');
  await releaseStream();

  // Byte-fragmented UTF-8 and CRLF, explicit provider error, and early EOF.
  // A controlled fetch stream lets us split in the middle of an emoji/frame.
  const cases = await page.evaluate(async () => {
    const originalFetch = window.fetch;
    const results = [];
    streamSpeed = 'instant';
    try {
      for (const ending of ['done', 'error', 'eof']) {
        const prefix = 'data: ' + JSON.stringify({ type: 'word', word: 'Unicode مرحبا 🌍 intact.' }) + '\r\n\r\n';
        const tail = ending === 'done' ? 'data: {"type":"done"}\r\n\r\n' : ending === 'error' ? 'data: {"type":"error","error":"upstream interrupted"}\r\n\r\n' : '';
        const bytes = new TextEncoder().encode(prefix + tail);
        window.fetch = (input, options) => String(input).includes('/stream-ui-test/stream') ? Promise.resolve(new Response(new ReadableStream({
          start(controller) { for (const byte of bytes) controller.enqueue(new Uint8Array([byte])); controller.close(); },
        }), { status: 200 })) : originalFetch(input, options);
        const msg = STATE.chats[0].messages[1];
        msg.text = ''; msg.status = 'streaming';
        await streamDirectBrainChat('stream-ui-test', 9102, 'test', []);
        results.push({ ending, text: msg.text, status: msg.status, live: liveStreams.size });
      }
    } finally { window.fetch = originalFetch; }
    return results;
  });
  assert.equal(cases[0].text, 'Unicode مرحبا 🌍 intact.');
  assert.equal(cases[0].status, 'done');
  for (const result of cases.slice(1)) {
    assert(result.text.startsWith('Unicode مرحبا 🌍 intact.'));
    assert.equal(result.status, 'error');
    assert.equal(result.live, 0);
  }
  // Reduced motion is immediate; Show now and finish never drop queued characters.
  const presenter = await page.evaluate(async () => {
    const updates = [];
    const presenter = createStreamPresenter((text) => updates.push(text), () => 60);
    presenter.push('One 🌍 ');
    presenter.flush();
    presenter.push('two مرحبا.');
    await presenter.finish();
    return updates.at(-1);
  });
  assert.equal(presenter, 'One 🌍 two مرحبا.');
  const tail = await page.evaluate(async () => {
    const text = 'long 🌍 reply '.repeat(1000);
    let visible = '';
    const started = performance.now();
    const presenter = createStreamPresenter((value) => { visible = value; }, () => 1, 'Prefix ');
    presenter.push(text);
    await presenter.finish();
    return { exact: visible === 'Prefix ' + text, elapsed: performance.now() - started };
  });
  assert(tail.exact && tail.elapsed < 7000, JSON.stringify(tail));
  await page.emulateMedia({ reducedMotion: 'reduce' });
  assert.equal(await page.evaluate(() => presentationRate() === Infinity), true);
  await page.locator('.settings-trigger').click();
  await page.locator('#stream-speed').selectOption('balanced');
  assert.equal(await page.evaluate(() => localStorage.getItem('mosh-desk-stream-speed')), 'balanced');
  await page.evaluate(() => {
    STATE.chats = window.__streamOriginal.chats;
    STATE.activeChatId = window.__streamOriginal.activeChatId;
    streamSpeed = window.__streamOriginal.speed;
    document.querySelector('#stream-speed').value = streamSpeed;
    localStorage.setItem('mosh-desk-stream-speed', streamSpeed);
    delete window.__streamOriginal;
    switchTab('chat');
    renderChatList();
    renderActiveChat();
  });
}
