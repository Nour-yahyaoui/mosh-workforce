// Wall UI contract only; crates/mosh-server/tests/wall_flow.py checks the real broker/transport.
import assert from 'node:assert/strict';
import { takeRoute } from './route-guard.mjs';
import { createRequire } from 'node:module';
const require = createRequire(new URL('../../../.cache/ui-tests/package.json', import.meta.url));
export async function verifyWallUi(page, directory) {
  const calls = [];
  let slowPair = false;
  let session = { session_id: null, status: 'Not paired' };
  const releaseWall = await takeRoute(page, '**/api/desk/wall/*', async (route) => {
    const action = route.request().url().split('/').at(-1);
    const body = route.request().postDataJSON();
    calls.push({ action, body });
    if (action === 'status') return route.fulfill({ json: session });
    if (action === 'start') {
      if (slowPair) await new Promise((resolve) => setTimeout(resolve, 500));
      assert.equal(body.consent, true);
      session = { session_id: 'wall-fixture', chat_id: body.chat_id, pending: null, status: 'Paired', expired: false };
      return route.fulfill({ json: { session_id:session.session_id, worker_token:'private-wall-fixture-token', base_url:'https://brain.example' } });
    }
    if (action === 'preview') return route.fulfill({ json: { context: 'Only this chat: reviewed context preview.' } });
    if (action === 'send') {
      assert.equal(body.chat_id, session.chat_id);
      session.pending = 'request-fixture'; session.status = 'Waiting for Arena · say check the wall';
      return route.fulfill({ json: { request_id:session.pending, status:'waiting' } });
    }
    if (action === 'revoke') { session = { session_id:null, status:'Not paired' }; return route.fulfill({ json:{ revoked:true } }); }
  });
  await page.evaluate(() => goHome());
  await page.locator('#chat-input').fill('/start-wall');
  await page.locator('#send-btn').click();
  await page.locator('#wall-dialog').waitFor();
  assert.equal(calls.filter((c) => c.action === 'send').length, 0);
  await page.locator('#wall-pair').click();
  await page.locator('#wall-error').filter({ hasText: 'Approve pairing first' }).waitFor();
  assert.equal(calls.filter((c) => c.action === 'start').length, 0);
  await page.locator('#wall-consent').check();
  await page.locator('#wall-pair').click();
  await page.locator('#wall-send-stage').waitFor();
  assert.equal(await page.locator('#wall-bundle-stage').isVisible(), true);
  assert.equal(calls.filter((c) => c.action === 'send').length, 0, 'pairing cannot submit a prompt');
  if (!await page.evaluate(() => !!window.axe)) await page.addScriptTag({ path: require.resolve('axe-core/axe.min.js') });
  const audit = async () => {
    const violations = await page.evaluate(async () => (await axe.run(document.querySelector('#wall-dialog'), { runOnly:{ type:'tag',values:['wcag2a','wcag2aa','wcag21aa'] } })).violations.map((v) => ({id:v.id, targets:v.nodes.map((n) => n.target)})));
    assert.deepEqual(violations, []);
  };
  await audit();
  await page.screenshot({ path: `${directory}/arena-wall-desktop.png` });
  await page.locator('#wall-preview').click();
  await page.locator('#wall-context').filter({}).waitFor();
  await page.waitForFunction(() => document.querySelector('#wall-context').value.includes('reviewed context'));
  assert.equal(await page.locator('#wall-share').isChecked(), false);
  await page.locator('#wall-prompt').fill('A hard question without shared memory');
  await page.locator('#wall-send').click();
  await page.locator('#wall-status').filter({ hasText:'Waiting for Arena' }).waitFor();
  assert.equal(calls.find((c) => c.action === 'send').body.context, '');
  assert.equal(await page.locator('#wall-send').isEnabled(), false);
  assert.equal(await page.evaluate(() => JSON.stringify(localStorage).includes('private-wall-fixture-token')), false);
  await page.locator('#wall-revoke').click();
  await page.locator('#wall-pair-stage').waitFor();
  await page.locator('#wall-consent').check();
  await page.locator('#wall-pair').click();
  await page.locator('#wall-preview').click();
  await page.waitForFunction(() => document.querySelector('#wall-context').value.includes('reviewed context'));
  await page.locator('#wall-share').check();
  await page.locator('#wall-prompt').fill('A hard question with explicitly shared memory');
  await page.locator('#wall-send').click();
  await page.locator('#wall-status').filter({hasText:'Waiting for Arena'}).waitFor();
  assert.equal(calls.filter((c) => c.action === 'send')[1].body.context, 'Only this chat: reviewed context preview.');
  // The wall lives behind the composer's "More" menu, so every reopen is: open the menu, click it.
  const openWall = async () => {
    // The button is hidden at phone widths on purpose, so the menu is reached in the chat layout
    // where it exists; the desktop width is briefly restored to do it.
    const width = page.viewportSize().width;
    if (width <= 520) {
      await page.setViewportSize({ width: 1200, height: 900 });
      await page.waitForFunction(() => document.querySelector('#composer-more')?.offsetParent !== null);
    }
    const more = page.locator('#composer-more');
    if (!(await more.evaluate((el) => el.open))) await more.locator('summary').click();
    await page.locator('#wall-open').click();
    if (width <= 520) await page.setViewportSize({ width, height: 844 });
  };
  await page.setViewportSize({ width:390,height:844 });
  await audit();
  assert.equal(await page.locator('#wall-dialog').evaluate((el) => el.scrollWidth <= el.clientWidth), true);
  await page.locator('#wall-dialog').evaluate((el) => { el.scrollTop = 0; });
  await page.screenshot({path:`${directory}/arena-wall-mobile.png`});
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => WALL.bundle === null && !document.querySelector('#wall-dialog').open);
  assert.equal(await page.evaluate(() => WALL.bundle), null, 'closing clears worker credential bundle');
  await openWall();
  await page.locator('#wall-revoke').click();
  await page.locator('#wall-pair-stage').waitFor();
  await page.keyboard.press('Escape');
  // A pairing response arriving after Escape must not restore the secret bundle.
  await openWall();
  await page.locator('#wall-consent').check();
  slowPair = true;
  await page.locator('#wall-pair').click();
  await page.keyboard.press('Escape');
  await page.waitForFunction(() => !WALL.busy);
  assert.equal(await page.evaluate(() => WALL.bundle), null);
  await openWall();
  await page.locator('#wall-revoke').click();
  await page.locator('#wall-pair-stage').waitFor();
  await page.keyboard.press('Escape');
  await releaseWall();
  await page.setViewportSize({width:1568,height:882});
}
