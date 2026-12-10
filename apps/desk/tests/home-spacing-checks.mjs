// Shared fixture/real-Rust checks for the quieter, compact home layout.
import assert from 'node:assert/strict';
export async function verifyHomeSpacing(page, directory) {
  const previous = await page.evaluate(() => themePreference);
  for (const [width, height] of [[1568, 882], [1536, 710], [1024, 768], [768, 844], [390, 844], [320, 640]]) {
    await page.setViewportSize({ width, height });
    for (const theme of ['dark', 'light']) {
      await page.evaluate((theme) => { goHome(); applyTheme(theme, false); document.activeElement?.blur(); }, theme);
      // Wait for token-driven color transitions before measuring/capturing a theme.
      await page.waitForFunction((theme) => getComputedStyle(document.body).backgroundColor === (theme === 'dark' ? 'rgb(5, 5, 5)' : 'rgb(255, 255, 255)'), theme);
      const geometry = await page.evaluate(() => {
        const rect = (selector) => { const b = document.querySelector(selector).getBoundingClientRect(); return {left:b.left,right:b.right,top:b.top,bottom:b.bottom,width:b.width,height:b.height}; };
        const icon = (selector) => rect(selector).width;
        return { logo:rect('.hero-mark'), welcome:rect('.home-welcome'), composer:rect('.composer'), actions:rect('.quick-actions'),
          input:rect('#chat-input'), send:rect('#send-btn'), settings:rect('.settings-trigger'),
          nav:rect('.bottom-nav'), rail:rect('.sidebar'), brand:icon('.brand svg'),
          icons:[icon('.composer-attach svg'),icon('.submit-command svg'),icon('.quick-action svg'),icon('.settings-trigger svg')],
          scrollWidth:document.documentElement.scrollWidth, viewport:innerWidth };
      });
      const label = `${width}×${height} ${theme}`;
      assert(geometry.logo.width <= 92 && geometry.logo.height <= 76, `${label}: smaller hero mark`);
      assert(geometry.icons.every((size) => size <= 21), `${label}: consistent small icons`);
      assert(geometry.brand <= 34, `${label}: smaller rail logo`);
      // The field is two rows by design: one line to type on, one row of controls under it. It
      // grows with the prompt and stops at 240px. Under 84 the controls would have to shrink below
      // a comfortable target, so 84 is the floor of "still a field, not a panel".
      assert(geometry.composer.height <= 84, `${label}: compact home composer`);
      assert(geometry.composer.width <= 822, `${label}: focused writing width`);
      assert(geometry.input.width > 100, `${label}: room for the actual prompt`);
      assert(geometry.welcome.bottom < geometry.composer.top && geometry.composer.bottom < geometry.actions.top, `${label}: clear vertical spacing`);
      assert(geometry.actions.left >= geometry.composer.left && geometry.actions.right <= geometry.composer.right, `${label}: action group aligned to composer`);
      // The visible button is 36px; the target it sits in must still be a comfortable one to hit.
      const target = await page.evaluate(() => {
        const b = document.querySelector('#send-btn').getBoundingClientRect();
        const pad = 4;
        return { w: b.width + pad * 2, h: b.height + pad * 2 };
      });
      assert(target.w >= 44 && target.h >= 44, `${label}: send target ${JSON.stringify(target)}`);
      assert(geometry.scrollWidth <= geometry.viewport, `${label}: no horizontal overflow`);
      if (width > 760) {
        assert(geometry.rail.width <= 88, `${label}: slimmer rail`);
        assert(geometry.settings.width >= 44 && geometry.settings.height >= 44, `${label}: usable desktop settings target`);
        assert(geometry.actions.bottom < height, `${label}: all home controls fit`);
      } else {
        assert(geometry.actions.bottom <= geometry.nav.top, `${label}: shortcuts above mobile navigation`);
      }
      if ([1568, 1536, 390].includes(width)) await page.screenshot({ path:`${directory}/compact-home-${width}-${theme}.png` });
    }
  }
  await page.setViewportSize({width:1568,height:882});
  await page.evaluate((preference) => applyTheme(preference, false), previous);
  // The next caller may run an axe contrast audit immediately. Restoring the
  // attribute alone does not mean the inherited foreground transition finished.
  await page.waitForFunction(() => {
    const dark=document.documentElement.dataset.theme==='dark';
    const body=getComputedStyle(document.body);
    return body.backgroundColor===(dark?'rgb(5, 5, 5)':'rgb(255, 255, 255)') && body.color===(dark?'rgb(255, 255, 255)':'rgb(5, 5, 5)');
  });
}
