// Browser-only contract tests, shared with the compiled Rust UI. Neon API calls
// are explicit fixtures here; neon-flow.py separately exercises real Postgres.
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
const require = createRequire(new URL('../../.cache/ui-tests/package.json', import.meta.url));
export async function verifyNeonUi(page, directory) {
  const calls = [];
  if (!await page.evaluate(() => !!window.axe)) await page.addScriptTag({ path: require.resolve('axe-core/axe.min.js') });
  const auditDialog = async () => {
    const violations = await page.evaluate(async () => (await axe.run(document.querySelector('#neon-dialog'), { runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21aa'] } })).violations);
    assert.deepEqual(violations.map((item) => ({ id: item.id, targets: item.nodes.map((node) => node.target) })), []);
  };
  const connection = 'postgresql://fixture:never-persist-this-secret@ep-test.neon.tech/neondb?sslmode=require';
  const sql = 'BEGIN;\nCREATE SCHEMA "mosh_preview";\nCREATE TABLE "mosh_preview"."projects" ("id" uuid PRIMARY KEY);\nCOMMIT;';
  let run = { id: 'ui-test', chat_id: 'ui-chat', purpose: 'production', namespace: 'mosh_preview', phase: 'connected', host: 'ep-test.neon.tech', database: 'neondb', summary: '', assumptions: [], reviews: [], sql: null, hash: null, error: null };
  await page.route('**/api/desk/neon/*', async (route) => {
    const body = route.request().postDataJSON();
    const action = route.request().url().split('/').at(-1);
    calls.push({ action, body });
    if (action === 'grant') {
      assert.equal(body.access_granted, true); assert.equal(body.purpose, 'production'); assert.equal(body.connection_string, connection);
      await route.fulfill({ json: { run, capability: 'temporary-memory-only-capability' } });
    } else if (action === 'plan') {
      run = { ...run, phase: 'ready', summary: 'Project tracker schema based on this chat.', assumptions: ['Separate access policies and recovery verification are needed.'], reviews: [
        { approved: false, good: ['Project identifiers'], risks: ['Missing integrity'], changes: ['Add primary keys'] },
        { approved: true, good: ['Primary keys and isolated namespace'], risks: ['Review application access policies'], changes: [] },
      ], sql, hash: 'reviewed-sql-hash' };
      await route.fulfill({ json: { run } });
    } else if (action === 'execute') {
      assert.equal(body.hash, 'reviewed-sql-hash'); assert.equal(body.confirmation, 'CREATE mosh_preview');
      assert.equal(body.production_ack, true); assert.equal(body.execution_approved, true);
      run = { ...run, phase: 'committed' };
      await route.fulfill({ json: { run } });
    } else if (action === 'revoke') await route.fulfill({ json: { disconnected: true } });
  });
  await page.setViewportSize({ width: 1568, height: 882 });
  await page.evaluate(() => { goHome(); openNeonAgent(); });
  assert.equal(await page.locator('.wave, [aria-label="waving hand"]').count(), 0);
  assert.equal(await page.locator('#neon-purpose-stage').isVisible(), true);
  assert.equal(await page.locator('#neon-connection').isVisible(), false);
  assert.equal(calls.length, 0);
  await auditDialog();
  await page.screenshot({ path: `${directory}/neon-purpose-desktop.png` });
  await page.locator('[data-neon-purpose="production"]').click();
  await page.locator('#neon-connection').fill(connection);
  await page.locator('#neon-plug').click();
  await page.locator('#neon-local-error').filter({ hasText: 'Confirm database access' }).waitFor();
  assert.equal(calls.length, 0, 'button cannot connect without access consent');
  await page.locator('#neon-access-consent').check();
  await page.locator('#neon-plug').click();
  await page.locator('#neon-target').filter({ hasText: 'neondb' }).waitFor();
  assert.equal(await page.locator('#neon-connection').inputValue(), '');
  assert.equal(await page.locator('#neon-sql-section').isVisible(), false);
  assert.equal(calls.filter((c) => c.action === 'execute').length, 0);
  await page.locator('#neon-requirements').fill('Use project tracking context in this chat.');
  await page.locator('#neon-plan').click();
  await page.locator('#neon-approval').waitFor();
  assert.equal(await page.locator('.neon-review').count(), 2);
  assert.equal(await page.locator('#neon-sql code').textContent(), sql + '\n');
  assert.equal(await page.locator('#neon-execute').isEnabled(), false);
  await auditDialog();
  await page.locator('#neon-sql-section').scrollIntoViewIfNeeded();
  await page.screenshot({ path: `${directory}/neon-reviewed-sql-desktop.png` });
  // These fixture secrets/capabilities must not be written by the UI to storage.
  assert.equal(await page.evaluate(() => JSON.stringify(localStorage).includes('never-persist-this-secret') || JSON.stringify(localStorage).includes('temporary-memory-only-capability')), false);
  await page.locator('#neon-confirmation').fill('CREATE mosh_preview');
  await page.locator('#neon-execution-approval').check();
  assert.equal(await page.locator('#neon-execute').isEnabled(), false, 'production needs its additional acknowledgement');
  await page.locator('#neon-production-ack').check();
  assert.equal(await page.locator('#neon-execute').isEnabled(), true);
  assert.equal(calls.filter((c) => c.action === 'execute').length, 0);
  await page.locator('#neon-execute').click();
  await page.locator('#neon-result').filter({ hasText: 'Schema created successfully' }).waitFor();
  assert.equal(calls.filter((c) => c.action === 'execute').length, 1);
  assert.equal(await page.locator('#neon-approval').isVisible(), false);
  await page.locator('#neon-new').click();
  await page.setViewportSize({ width: 390, height: 844 });
  await auditDialog();
  await page.screenshot({ path: `${directory}/neon-purpose-mobile.png` });
  assert.equal(await page.locator('#neon-dialog').evaluate((el) => el.scrollWidth <= el.clientWidth), true);
  await page.locator('[data-neon-purpose="development"]').click();
  assert.equal(await page.locator('#neon-dialog').evaluate((el) => el.scrollWidth <= el.clientWidth), true);
  await page.keyboard.press('Escape');
  assert.equal(await page.locator('#neon-dialog').isVisible(), false);
  await page.evaluate(() => { NEON = { purpose: null, run: null, capability: null, busy: false }; });
  await page.unroute('**/api/desk/neon/*');
  await page.setViewportSize({ width: 1568, height: 882 });
}
