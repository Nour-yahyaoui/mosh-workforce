// The tier meter and toggle must render the mosh-i18n catalogue, not English
// literals: the same controls in Arabic (rtl) and English, with the page restored
// afterwards so the rest of the suite sees the state it started with.
import assert from 'node:assert/strict';
import { readI18nBundle } from './ui-fixture.mjs';

export async function verifyTierI18n(page) {
  const bundle = readI18nBundle();
  const en = bundle.catalogue.en;
  const ar = bundle.catalogue.ar;
  const seen = await page.evaluate(() => {
    const toggle = document.getElementById('tier-toggle');
    const label = document.getElementById('tier-label');
    const meter = document.getElementById('tier-meter');
    const text = document.getElementById('tier-meter-text');
    const original = { pressed: toggle.getAttribute('aria-pressed'), hidden: meter.hidden };
    const out = { startupLabel: label.textContent, defaultLanguage: uiLanguage() };
    const quota = { percent_used: 34, remaining: 2, allowance: 3, resets_at: '00:00' };
    const spent = { percent_used: 100, remaining: 0, allowance: 3, resets_at: '00:00' };
    toggle.setAttribute('aria-pressed', 'true');
    renderTierToggle('ar-TN');
    out.ar = { codingLabel: label.textContent, codingTitle: toggle.title, labelDir: label.dir };
    toggle.setAttribute('aria-pressed', 'false');
    renderTierToggle('ar-TN');
    Object.assign(out.ar, { planningLabel: label.textContent, planningTitle: toggle.title });
    renderTierMeter(quota, 'ar-TN');
    out.ar.meterLeft = text.textContent;
    out.ar.meterDir = text.dir;
    renderTierMeter(spent, 'ar-TN');
    out.ar.meterSpent = text.textContent;
    out.ar.notices = [uiText('tier.coding_on', 'ar-TN'), uiText('tier.planning_on', 'ar-TN')];
    out.ar.unknown = uiText('tier.no_such_key', 'ar-TN');
    out.mirror = {
      arTag: uiLanguage('ar-TN'),
      frTag: uiLanguage('fr-FR'),
      deTag: uiLanguage('de-DE'),
      frLabel: uiText('tier.coding_label', 'fr-FR'),
      frDir: uiDirection('fr-FR'),
      arDir: uiDirection('ar-TN'),
      enTitle: uiText('tier.heavy_title', 'en'),
    };
    // Restore the page exactly as the suite found it.
    toggle.setAttribute('aria-pressed', original.pressed);
    renderTierToggle();
    meter.hidden = original.hidden;
    text.textContent = '';
    text.removeAttribute('dir');
    return out;
  });
  // Startup is the browser's English, straight from the catalogue.
  assert.equal(seen.defaultLanguage, 'en', 'fixture browser reports en-US');
  assert.equal(seen.startupLabel, en['tier.planning_label']);
  // Arabic, straight from the catalogue — never a hardcoded literal.
  assert.equal(seen.ar.codingLabel, ar['tier.coding_label']);
  assert.notEqual(seen.ar.codingLabel, en['tier.coding_label']);
  assert.equal(seen.ar.codingTitle, ar['tier.heavy_title']);
  assert.equal(seen.ar.planningLabel, ar['tier.planning_label']);
  assert.equal(seen.ar.planningTitle, ar['tier.planning_title']);
  assert.equal(seen.ar.meterLeft, ar['tier.requests_left'].replace('{left}', '2').replace('{allowance}', '3'));
  assert.equal(seen.ar.meterDir, 'rtl');
  assert.equal(seen.ar.meterSpent, ar['tier.no_requests_left'].replace('{resets_at}', '00:00'));
  assert.equal(seen.ar.notices[0], ar['tier.coding_on']);
  assert.equal(seen.ar.notices[1], ar['tier.planning_on']);
  assert.equal(seen.ar.unknown, 'tier.no_such_key', 'an unknown key renders as the key');
  // The mirrors the Rust API pins: tags resolve, unknown tags fall back, direction holds.
  assert.deepEqual(seen.mirror, {
    arTag: 'ar',
    frTag: 'fr',
    deTag: 'en',
    frLabel: bundle.catalogue.fr['tier.coding_label'],
    frDir: 'ltr',
    arDir: 'rtl',
    enTitle: en['tier.heavy_title'],
  });
}
