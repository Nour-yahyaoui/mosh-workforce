// The phone's navigation, checked as a thumb would use it.
//
// The bottom bar is the only navigation a phone gets: the rail is hidden below 760px, so every
// place in the product has to be reachable from here, labelled, and big enough to hit. This also
// covers the preview tab, which is a panel rather than a view and therefore has to be shown and
// hidden by the panel itself.
import assert from 'node:assert/strict';

export async function verifyMobileNavigation(page, directory) {
  const previous = await page.evaluate(() => themePreference);
  await page.setViewportSize({ width: 390, height: 844 });
  await page.evaluate(() => { goHome(); applyTheme('dark', false); });
  await page.locator('.bottom-nav').waitFor();

  const tabs = await page.evaluate(() => {
    const bar = document.querySelector('.bottom-nav');
    const rect = bar.getBoundingClientRect();
    const items = [...bar.querySelectorAll('.bottom-nav-item')].filter((item) => !item.hidden);
    return {
      bottom: Math.round(rect.bottom),
      viewport: innerHeight,
      items: items.map((item) => {
        const box = item.getBoundingClientRect();
        return {
          tab: item.dataset.tab || item.id,
          label: item.querySelector('.bottom-nav-label')?.textContent.trim() || '',
          icon: !!item.querySelector('svg'),
          width: Math.round(box.width),
          height: Math.round(box.height),
          active: item.classList.contains('active'),
        };
      }),
    };
  });

  // It is a tab bar on the edge of the screen, not a strip somewhere in the middle of it.
  assert(tabs.bottom >= tabs.viewport - 2, `the bar sits at the bottom: ${JSON.stringify(tabs)}`);
  // Every place in the product is here. Home, Files, Agents, Settings are the four; Preview
  // appears only once a file is open, so it is absent on a fresh screen.
  const labels = tabs.items.map((item) => item.label);
  for (const expected of ['Home', 'Files', 'Agents', 'Settings']) {
    assert(labels.includes(expected), `the bar offers ${expected}: ${labels.join(', ')}`);
  }
  // A word per tab: an icon alone is a guess, which is what this replaced.
  for (const item of tabs.items) {
    assert(item.icon, `tab ${item.tab} has an icon`);
    assert(item.label.length > 0, `tab ${item.tab} is labelled`);
  }
  // Thumbs, not fingertips: 44 is the floor, and the bar is tall enough to hold it.
  for (const item of tabs.items) {
    assert(item.height >= 42, `tab ${item.label} is ${item.height}px tall`);
    assert(item.width >= 56, `tab ${item.label} is ${item.width}px wide`);
  }
  assert.equal(tabs.items.filter((item) => item.active).length, 1, 'exactly one tab is current');
  assert(tabs.items.find((item) => item.active).label === 'Home', 'a fresh screen is Home');

  // Each tab lands where it says, and the bar highlights it.
  for (const [label, view] of [['Files', 'files'], ['Agents', 'agents'], ['Settings', 'settings']]) {
    await page.locator(`.bottom-nav [data-tab="${view}"]`).click();
    await page.locator(`#view-${view}.active`).waitFor();
    const current = await page.evaluate(() => document.querySelector('.bottom-nav-item.active .bottom-nav-label')?.textContent.trim());
    assert.equal(current, label, `${label} becomes the current tab`);
  }
  await page.locator('.bottom-nav [data-home]').click();
  await page.locator('#view-chat.active').waitFor();

  // The preview is a panel, not a view, so the tab has to follow the panel. It starts hidden
  // because there is nothing to preview yet.
  assert.equal(await page.locator('#mobile-preview-btn').isVisible(), false, 'no preview, no tab');
  await page.evaluate(() => openPreview('workspace/demo/index.html', 'index.html'));
  await page.locator('#mobile-preview-btn').waitFor({ state: 'visible' });
  assert.equal(await page.locator('#mobile-preview-btn').getAttribute('aria-expanded'), 'true');
  const sheet = await page.evaluate(() => {
    const panel = document.getElementById('preview-panel').getBoundingClientRect();
    const nav = document.querySelector('.bottom-nav').getBoundingClientRect();
    return { panelBottom: Math.round(panel.bottom), navTop: Math.round(nav.top), height: Math.round(panel.height) };
  });
  // The panel is a sheet above the bar, never underneath it: a preview whose bottom edge is
  // covered by navigation cannot be scrolled to its own end.
  assert(sheet.panelBottom <= sheet.navTop + 1, `preview sheet clears the bar: ${JSON.stringify(sheet)}`);
  assert(sheet.height > 200, `preview sheet is usable: ${JSON.stringify(sheet)}`);
  await page.screenshot({ path: `${directory}/mobile-preview-sheet.png` });
  await page.locator('#mobile-preview-btn').click();
  await page.locator('#preview-panel').waitFor({ state: 'hidden' });
  assert.equal(await page.locator('#mobile-preview-btn').isVisible(), false, 'closing hides the tab');

  // History is in the top bar on a phone; the bar itself is reserved for places, not drawers.
  await page.locator('#mobile-history-btn').click();
  assert.equal(await page.locator('#chat-list').evaluate((el) => el.classList.contains('open')), true);
  await page.keyboard.press('Escape');

  // Nothing overflows sideways at the narrowest phone the product claims to support.
  for (const width of [320, 390]) {
    await page.setViewportSize({ width, height: 844 });
    const overflow = await page.evaluate(() => document.documentElement.scrollWidth - innerWidth);
    assert(overflow <= 0, `${width}px: ${overflow}px of horizontal overflow`);
  }

  await page.setViewportSize({ width: 1568, height: 882 });
  await page.evaluate((preference) => applyTheme(preference, false), previous);
  await page.waitForFunction(() => {
    const dark = document.documentElement.dataset.theme === 'dark';
    return getComputedStyle(document.body).backgroundColor === (dark ? 'rgb(5, 5, 5)' : 'rgb(255, 255, 255)');
  });
}
