// A page that asks for something the preview policy refuses, and the notice that says so.
//
// The rule in ADR 0010 is deliberate: a preview may load four pinned libraries and nothing else, and
// images must be `data:` or `blob:` so a page cannot phone home through a pixel. The failure it
// causes is silent — the page renders and looks finished — so a model that writes
// `<img src="https://picsum.photos/...">` produces a page with holes and no explanation. This
// checks the explanation.
import assert from 'node:assert/strict';

// The page from the reported bug, trimmed to the parts that matter: three remote images, one
// inline SVG illustration, and a stylesheet served beside the page.
const REMOTE_IMAGES = `<!DOCTYPE html>
<html lang="en"><head><meta charset="UTF-8"><title>Urban Thread Co.</title>
<style>body{margin:0;font-family:system-ui}</style></head>
<body>
  <h1>Elevate Your Everyday</h1>
  <article><img src="https://picsum.photos/seed/tee/600/400" alt="Organic cotton tee"></article>
  <article><img src="https://picsum.photos/seed/hoodie/600/400" alt="Recycled fleece hoodie"></article>
  <article><img src="https://picsum.photos/seed/shorts/600/400" alt="Linen shorts"></article>
  <svg width="100" height="100" viewBox="0 0 100 100" aria-hidden="true"><circle cx="50" cy="50" r="40"/></svg>
  <img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" alt="inline pixel">
</body></html>`;

export async function verifyPreviewNotice(page) {
  const saved = await page.evaluate(() => ({ chats: STATE.chats, activeChatId: STATE.activeChatId }));
  const routes = {
    'clean-page.html': '<!doctype html><html><body><h1>Hello</h1><img src="data:image/gif;base64,R0lGODlhAQABAAAAACw=" alt="ok"></body></html>',
    'remote-images.html': REMOTE_IMAGES,
  };
  // A handler for the file read, so both pages come from the fixture's own store.
  const { takeRoute } = await import('./route-guard.mjs');
  const release = await takeRoute(page, '**/api/desk/local-file*', async (route) => {
    const key = new URL(route.request().url()).searchParams.get('key') || '';
    const name = key.split('/').pop();
    const body = routes[name] || '';
    if (!body) return route.fulfill({ status: 404, json: { error: 'file not found' } });
    await route.fulfill({ json: { name, content: body, preview_url: `/api/desk/workspace-file?key=${encodeURIComponent(key)}` } });
  });

  try {
    // A page that keeps to the policy gets no notice at all: a warning on a working page is its
    // own bug, because it teaches a person to ignore the notice.
    await page.evaluate(() => openPreview('chat-x/build/clean-page.html', 'clean-page.html'));
    await page.waitForFunction(() => !document.getElementById('preview-panel').hidden);
    await page.waitForTimeout(100);
    assert.equal(await page.locator('#preview-notice').isVisible(), false, 'a clean page gets no notice');

    await page.evaluate(() => openPreview('chat-x/build/remote-images.html', 'remote-images.html'));
    const notice = page.locator('#preview-notice');
    await notice.waitFor({ state: 'visible' });
    const text = await notice.textContent();

    // Three remote images, and not the inline one: the count is what a person needs to understand
    // the hole, and counting the data: image would make it wrong.
    assert.match(text, /3 images/, text);
    assert.match(text, /pinned libraries/, text);
    assert.equal(await page.locator('#preview-frame').isVisible(), true, 'the page still shows');

    await page.screenshot({ path: '.cache/ui-screenshots/preview-notice.png' });

    // Closing the panel clears it, so the next page cannot inherit a stale warning.
    await page.evaluate(() => closePreview());
    assert.equal(await page.locator('#preview-notice').isVisible(), false, 'closing clears the notice');

    // A stylesheet is shown as text, not run: it has no images to lose and no notice is due.
    await page.evaluate(() => openPreview('chat-x/build/clean-page.html', 'clean.css'));
    await page.waitForTimeout(100);
    assert.equal(await page.locator('#preview-notice').isVisible(), false, 'text files get no notice');
    await page.evaluate(() => closePreview());
  } finally {
    await release();
    await page.evaluate((state) => {
      STATE.chats = state.chats;
      STATE.activeChatId = state.activeChatId;
      renderActiveChat();
    }, saved);
  }
}
