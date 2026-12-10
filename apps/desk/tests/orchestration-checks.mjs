// The run surface, exercised through the real state-refresh -> transcript -> render path in both
// browser suites.
//
// This file used to assert the orchestration card: `#orch-<id> .stage-badge` with a completion
// tick, an inline SVG topology, and a `.perm-banner` reading "GitHub Download Permission Needed".
// That card is gone -- it answered "which agents exist" when the question was "what came out" --
// so those assertions were testing a surface a person no longer sees, and passing on markup that
// had stopped being rendered.
//
// What replaces it is checked here, and only what a person can see:
//
//  - the answer is rendered as a document, with the run id as its handle;
//  - each produced file is listed by the name a person would recognise;
//  - a run that needs permission asks in a sentence, and the two buttons call the real handlers;
//  - a run where nothing answered says so, and never claims to be ready.
//
// Two regressions are pinned here because they were only ever found by looking at the page: a
// top-level exception in `app.js` that silently stopped everything after it from initialising,
// and a preview that rendered every page as source because it trusted a label over the file.
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { takeRoute } from './route-guard.mjs';

const RUN_ID = 'orchestration-regression-run';

function runFixture(chatId) {
  return {
    id: RUN_ID,
    chat_id: chatId,
    stage: 'ready',
    progress: 100,
    goal: 'build a pricing page for the shop',
    needs_download_permission: false,
    missing_agents: [],
    skills: [],
    memory_turns_count: 0,
    gateway_url: '/agents',
    logs: [],
    answered_agents: 1,
    unanswered_agents: 0,
    artifacts: [
      { name: `${chatId}/pricing-page.html`, lang: 'html', size: 512, source_agent: 'ui_builder' },
      { name: `${chatId}/pricing-page.css`, lang: 'css', size: 128, source_agent: 'ui_builder' },
    ],
    merged_summary: '## A pricing page\n\nThree plans, responsive below 900px.',
    agents: [
      {
        id: 'ui_builder',
        name: 'UI & Frontend Crafter',
        role: 'implementation',
        task: 'Build the page',
        status: 'done',
        mechanics: [{ phase: 'layout', label: 'Layout' }],
        active_phase: 'layout',
        output: '## A pricing page\n\nThree plans, responsive below 900px.',
      },
    ],
  };
}

export async function verifyOrchestrationCards(page, options = {}) {
  // The state document names a run's artifacts, but a preview is served by the binary from
  // `workspaces/<chat>/<file>` on disk. Against the mocked fixture that path does not exist, so
  // "could not be read" is the honest answer and the assertion would be testing the fixture's
  // imagination. The live suite has a real data directory, so it seeds the file it previews;
  // without one, the preview assertions are skipped and the artifact list is still checked.
  const dataDir = options.dataDir || null;
  // A page that threw at parse time still answers `typeof renderRun` -- as "undefined". That is
  // exactly how a dead app.js passed for a working one, so check the functions the surface is
  // built from, by name, before checking anything they draw.
  const scope = await page.evaluate(() => ({
    renderRun: typeof renderRun,
    openPreview: typeof openPreview,
    closePreview: typeof closePreview,
    renderOrchestrationCard: typeof renderOrchestrationCard,
    errors: window.__moshPageErrors || [],
  }));
  assert.equal(scope.renderRun, 'function', 'renderRun is missing: app.js stopped initialising');
  assert.equal(scope.openPreview, 'function', 'the preview panel did not load');
  assert.equal(scope.renderOrchestrationCard, 'undefined', 'the removed orchestration card is back');
  assert.deepEqual(scope.errors, [], `the page threw: ${scope.errors.join(' | ')}`);

  const original = await page.evaluate(() => ({ chatId: STATE.activeChatId, tab: STATE.activeTab }));
  const chat = { id: 'orchestration-render-regression', title: 'Run rendering', messages: [], session_id: 'test' };
  const releaseState = await takeRoute(page, '**/api/desk/state', async (route) => {
    const response = await route.fetch();
    const data = await response.json();
    data.state.chats = [chat, ...data.state.chats.filter((c) => c.id !== chat.id)];
    await route.fulfill({ json: data });
  });

  try {
    await page.evaluate((id) => { STATE.activeChatId = id; switchTab('chat'); }, chat.id);

    // 1. A finished run is a document with its files, not a card with a badge.
    chat.messages = [{ id: 99001, role: 'assistant', author: 'Mosh', status: 'done', text: '', ts: Date.now(), run: runFixture(chat.id) }];
    await page.evaluate(() => fetchDeskState());
    const run = page.locator(`#run-${RUN_ID}`);
    assert.equal(await run.count(), 1, 'a finished run must render at its handle');
    assert.match(await run.innerText(), /A pricing page/, 'the answer text is missing');
    assert.equal(await page.locator('.orch-card, .stage-badge, .perm-banner').count(), 0, 'old card markup came back');
    assert.equal(await page.locator('.artifacts .artifact-list li').count(), 2, 'both produced files must be listed');
    assert.match(await page.locator('.artifacts').innerText(), /pricing-page\.html/, 'files must be named, not keyed');
    assert.doesNotMatch(await page.locator('.artifacts').innerText(), /orchestration-render-regression\//, 'the chat id must not be shown as a file name');

    // 2. The trace is one line, closed, and does not invent a READY for a run that never ran.
    assert.equal(await page.locator(`#run-${RUN_ID} .trace[open]`).count(), 0, 'the trace must start closed');
    assert.match(await page.locator(`#run-${RUN_ID} .trace > summary`).innerText(), /1 step/, 'the trace counts steps');

    const neverRan = runFixture(chat.id);
    neverRan.stage = 'ready';
    neverRan.answered_agents = 0;
    neverRan.unanswered_agents = 1;
    neverRan.artifacts = [];
    neverRan.merged_summary = '## Not run yet\n\nNo model answered.';
    neverRan.agents = [{ ...neverRan.agents[0], status: 'skipped', output: '' }];
    chat.messages = [{ id: 99002, role: 'assistant', author: 'Mosh', status: 'done', text: '', ts: Date.now(), run: neverRan }];
    await page.evaluate(() => fetchDeskState());
    const status = (await page.locator(`#run-${RUN_ID} .trace-when`).innerText()).toLowerCase();
    assert.notEqual(status, 'ready', 'a run where nothing answered must not report ready');
    assert.match(await page.locator(`#run-${RUN_ID}`).innerText(), /Not run yet/, 'it must say why');

    // 3. A run that needs permission asks in a sentence, and the buttons are wired to handlers.
    const blocked = runFixture(chat.id);
    blocked.stage = 'proposal';
    blocked.needs_download_permission = true;
    blocked.missing_agents = ['coder', 'ui_builder'];
    blocked.answered_agents = 0;
    blocked.artifacts = [];
    blocked.merged_summary = '';
    chat.messages = [{ id: 99003, role: 'assistant', author: 'Mosh', status: 'done', text: '', ts: Date.now(), run: blocked }];
    await page.evaluate(() => fetchDeskState());
    const decision = page.locator(`#run-${RUN_ID} .decision`);
    assert.equal(await decision.count(), 1, 'a blocked run must ask once, in place');
    // Said as a sentence about the person's computer: how many, which, and what happens to them.
    const ask = await decision.innerText();
    assert.match(ask, /2 specialists/, 'it must say how many it needs');
    assert.match(ask, /coder/, 'and which ones, by name');
    assert.match(ask, /not on this computer/, 'and that they are missing here');
    assert.match(ask, /download/i, 'and what pressing the button will download');
    assert.match(ask, /private agents folder/, 'and where they will be kept');
    assert.match(ask, /Nothing is uploaded/i, 'and what will not happen');
    assert.equal(
      await decision.locator('button.btn-primary').innerText(),
      'Download and run',
      'the primary action names what it does',
    );
    assert.equal(await decision.locator('button').count(), 2, 'exactly two choices');
    const wired = await page.evaluate((id) => {
      const approve = document.querySelector(`#run-${id} [data-approve-run]`);
      const cancel = document.querySelector(`#run-${id} [data-cancel-run]`);
      return {
        approveFn: typeof window.approveRun,
        cancelFn: typeof window.cancelRun,
        runId: approve?.dataset.runId,
        chatId: approve?.dataset.approveRun,
        cancelRunId: cancel?.dataset.runId,
      };
    }, RUN_ID);
    assert.equal(wired.approveFn, 'function', 'the permission button has no handler');
    assert.equal(wired.cancelFn, 'function', 'the cancel button has no handler');
    assert.equal(wired.runId, RUN_ID, 'the approval button does not carry the run id');
    assert.equal(wired.cancelRunId, RUN_ID, 'the cancel button does not carry the run id');
    assert.equal(wired.chatId, chat.id, 'the approval button does not carry the chat id');

    // 4. The preview panel opens beside the conversation and renders a page as a page.
    if (dataDir) {
      // A page and the stylesheet it asks for, written the way a run writes them: one folder per
      // answer, `<data>/workspaces/<chat>/<project>/<file>`. The folder is what the preview URL is
      // built from, so a page outside one has no URL and would be shown as source -- the assertion
      // that caught this shipped a page in the older flat layout and proved only that it failed.
      const project = 'pricing-page-3f2a9c';
      const pageDir = path.join(dataDir, 'workspaces', chat.id, project);
      fs.mkdirSync(pageDir, { recursive: true });
      fs.writeFileSync(path.join(pageDir, 'pricing-page.html'), [
        '<!doctype html><html><head><link rel="stylesheet" href="pricing.css"></head>',
        '<body><h1>A pricing page</h1></body></html>',
      ].join(''));
      // The stylesheet says a colour nothing else in the desk uses, so finding it in the frame's
      // computed style means the browser really fetched the sibling file by the name the page
      // asked for -- the failure the user reported was a page that rendered with no stylesheet at
      // all, which no markup assertion can distinguish from a correct page.
      fs.writeFileSync(path.join(pageDir, 'pricing.css'), 'h1 { color: rgb(1, 2, 3); }');
      // The real reader takes a key with a source prefix, which is what an artifact chip
      // builds (`workspace:<chat>/<project>/<file>`). The mocked fixture answered any string, so a
      // key without the prefix looked correct here and 404'd against the binary.
      await page.evaluate((key) => openPreview(key, 'pricing-page.html'),
        `workspace:${chat.id}/${project}/pricing-page.html`);
      await page.waitForFunction(() => !document.getElementById('preview-panel').hidden, null, { timeout: 5000 });
      const frame = page.frameLocator('#preview-frame');
      await frame.locator('h1').waitFor({ timeout: 5000 });
      const preview = await page.evaluate(() => ({
        title: document.getElementById('preview-title').textContent,
        isFrame: !document.getElementById('preview-frame').hidden,
        src: document.getElementById('preview-frame').getAttribute('src') || '',
        srcdoc: document.getElementById('preview-frame').getAttribute('srcdoc') || '',
        empty: document.getElementById('preview-empty').hidden ? '' : document.getElementById('preview-empty').textContent,
      }));
      assert.equal(preview.title, 'pricing-page.html', 'the panel must name the file');
      assert.equal(preview.isFrame, true, `an html file must preview as a page, not as source (${preview.empty})`);
      assert.match(preview.src, /\/api\/desk\/preview\//, 'a page must be fetched by URL, not injected');
      assert.equal(preview.srcdoc, '', 'a srcdoc document has no base URL, so its stylesheet would 404');
      assert.equal(await frame.locator('h1').textContent(), 'A pricing page', 'the page did not reach the frame');
      assert.equal(
        await frame.locator('h1').evaluate((el) => getComputedStyle(el).color),
        'rgb(1, 2, 3)',
        'the stylesheet the page asked for was not served beside it',
      );
      await page.evaluate(() => closePreview());
    }
    assert.equal(await page.evaluate(() => document.getElementById('preview-panel').hidden), true, 'the panel must close');

    // 5. Reading a missing file says so instead of showing a blank panel.
    await page.evaluate(() => openPreview('workspace:gone/missing.html', 'missing.html'));
    await page.waitForFunction(() => !document.getElementById('preview-empty').hidden, null, { timeout: 5000 });
    assert.match(await page.locator('#preview-empty').innerText(), /could not be read|no se pudo|نقراوه|نقرأ/i);
    await page.evaluate(() => closePreview());
  } finally {
    // Remove the file this test wrote. A test that leaves a produced file in the data directory
    // is indistinguishable from a desk that wrote one when no model answered — which is exactly
    // what the end-to-end smoke test asserts against, in the same run, on the same disk.
    if (dataDir) {
      fs.rmSync(path.join(dataDir, 'workspaces', chat.id), { recursive: true, force: true });
    }
    await releaseState();
    await page.evaluate(async (saved) => {
      STATE.activeChatId = saved.chatId;
      await fetchDeskState();
      switchTab(saved.tab);
    }, original);
  }
}
