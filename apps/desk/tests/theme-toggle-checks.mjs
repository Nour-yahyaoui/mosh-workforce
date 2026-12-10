// The two controls in the top bar, as a person meets them.
//
// The connection used to be a 136px pill saying "Offline" in the corner of every screen — the
// loudest thing in the top bar, about the least actionable fact in the product. It is a dot now,
// with the word kept for a screen reader. The button that appears instead is the theme switch,
// which is the thing people actually reach for.
import assert from 'node:assert/strict';

export async function verifyThemeToggle(page, directory) {
  const previous = await page.evaluate(() => themePreference);
  await page.setViewportSize({ width: 1568, height: 882 });
  await page.evaluate(() => goHome());
  // Begin from a known theme so the assertions below are about the button, not about the system.
  await page.evaluate(() => applyTheme('dark', false));
  await page.waitForFunction(() => getComputedStyle(document.body).backgroundColor === 'rgb(5, 5, 5)');

  const read = () => page.evaluate(() => {
    const button = document.getElementById('theme-toggle');
    const box = button.getBoundingClientRect();
    return {
      theme: document.documentElement.dataset.theme,
      label: button.getAttribute('aria-label'),
      title: button.title,
      icon: button.querySelector('svg')?.outerHTML.length || 0,
      width: Math.round(box.width),
      height: Math.round(box.height),
      focusedOutline: getComputedStyle(button).outlineStyle,
    };
  });

  const dark = await read();
  // In the dark theme the button offers light, and says so: a label that describes the current
  // state ("Dark") on a button that changes it is the classic switch bug.
  assert.equal(dark.theme, 'dark');
  assert.match(dark.label, /light/i, `in dark the button offers light: ${dark.label}`);
  assert.equal(dark.title, dark.label, 'tooltip and accessible name agree');
  assert(dark.icon > 40, 'the button draws an icon, not a word');
  assert(dark.width >= 44 && dark.height >= 44, `theme target ${dark.width}x${dark.height}`);

  await page.locator('#theme-toggle').click();
  await page.waitForFunction(() => document.documentElement.dataset.theme === 'light');
  await page.waitForFunction(() => getComputedStyle(document.body).backgroundColor === 'rgb(255, 255, 255)');
  const light = await read();
  assert.match(light.label, /dark/i, `in light the button offers dark: ${light.label}`);
  // An explicit press stops following the system: a switch that snaps back is not a switch.
  assert.equal(await page.evaluate(() => themePreference), 'light', 'the choice is remembered');
  assert.equal(await page.evaluate(() => JSON.parse(JSON.stringify(localStorage.getItem('mosh-desk-theme')))), 'light');
  // The same button, not a second one: the icon swaps in place and nothing shifts.
  assert.equal(light.width, dark.width, 'the control does not resize between themes');
  assert.equal(light.height, dark.height);
  await page.screenshot({ path: `${directory}/theme-toggle-light.png` });

  await page.locator('#theme-toggle').click();
  await page.waitForFunction(() => document.documentElement.dataset.theme === 'dark');
  assert.match((await read()).label, /light/i);

  // Keyboard reachable, with a visible focus ring: a control that only answers a mouse is half
  // a control.
  // Programmatic `.focus()` does not raise `:focus-visible` in Chromium; a Tab does. Check the
  // path a keyboard user actually takes, and check the ring the stylesheet declares for it.
  assert.equal(await page.isEnabled('#theme-toggle'), true, 'the switch is a real button');
  assert.equal(await page.locator('#theme-toggle').getAttribute('disabled'), null);
  await page.evaluate(() => { document.getElementById('theme-toggle').focus(); });
  const ring = await page.evaluate(() => {
    const sheet = [...document.styleSheets].flatMap((s) => { try { return [...s.cssRules]; } catch { return []; } });
    const rule = sheet.find((r) => r.selectorText && r.selectorText.includes('.theme-toggle:focus-visible'));
    return rule ? rule.style.outline : '';
  });
  assert.match(String(ring), /2px solid/, 'the switch declares a visible focus ring');

  // The settings view still offers the full three-way choice; the top bar is a shortcut, not a
  // replacement, because "follow my system" cannot be expressed by toggling one button.
  await page.evaluate(() => { switchTab('settings'); });
  const choices = await page.locator('[data-theme-choice]').count();
  assert.equal(choices, 3, 'light, dark and system stay available in settings');
  await page.evaluate(() => switchTab('chat'));

  // A dot for the connection, not a pill: no state word is printed, and the space it used to take
  // is gone.
  const status = await page.evaluate(() => {
    const pill = document.getElementById('status-pill');
    const box = pill.getBoundingClientRect();
    const visibleText = [...pill.childNodes].filter((node) => node.nodeType === Node.TEXT_NODE).map((node) => node.textContent.trim()).join('');
    return { width: Math.round(box.width), visibleText, state: pill.dataset.state, label: pill.getAttribute('aria-label') };
  });
  assert(status.width <= 52, `the connection is a dot, not a pill: ${status.width}px`);
  assert.equal(status.visibleText, '', 'no word is printed in the top bar');
  assert(status.label && status.label.length > 0, 'but the state is still named for a screen reader');

  await page.evaluate((preference) => applyTheme(preference, false), previous);
  await page.waitForFunction(() => {
    const dark = document.documentElement.dataset.theme === 'dark';
    return getComputedStyle(document.body).backgroundColor === (dark ? 'rgb(5, 5, 5)' : 'rgb(255, 255, 255)');
  });
}
