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
  await verifyLanguageChoice(page, bundle);
  await verifyPageDirection(page, bundle);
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

// Derja is the fourth language and nothing detects it, so the only proof that matters is that
// a person can reach it: pick it, see Derja render, and have the choice survive a reload.
export async function verifyLanguageChoice(page, bundle) {
  const derja = bundle.catalogue.derja;
  const en = bundle.catalogue.en;
  const out = await page.evaluate(() => {
    const picker = document.getElementById('language-picker');
    const before = {
      stored: localStorage.getItem('mosh-desk-language'),
      pressed: [...picker.querySelectorAll('button[data-language]')]
        .filter((b) => b.getAttribute('aria-pressed') === 'true')
        .map((b) => b.dataset.language),
    };
    // What a click on the TN button does — the same path the delegated listener takes.
    const clicked = picker.querySelector('button[data-language="derja"]');
    const seen = { title: clicked.title, label: clicked.textContent };
    clicked.click();
    const after = {
      stored: localStorage.getItem('mosh-desk-language'),
      resolved: uiLanguage(),
      pressed: [...picker.querySelectorAll('button[data-language]')]
        .filter((b) => b.getAttribute('aria-pressed') === 'true')
        .map((b) => b.dataset.language),
      label: document.getElementById('tier-label').textContent,
      title: document.getElementById('tier-toggle').title,
      notice: uiText('tier.coding_on'),
      htmlLang: document.documentElement.lang,
      dir: document.documentElement.dir,
      pickerDir: picker.dir,
      // An explicit tag still wins over the stored choice, so a link can carry its language.
      explicit: [uiLanguage('en'), uiLanguage('fr-CA')],
    };
    // Put the page back the way the suite found it.
    if (before.stored) localStorage.setItem('mosh-desk-language', before.stored);
    else localStorage.removeItem('mosh-desk-language');
    setUiLanguage(uiLanguage('en'));
    if (before.stored) localStorage.setItem('mosh-desk-language', before.stored);
    else localStorage.removeItem('mosh-desk-language');
    renderLanguagePicker();
    return { before, seen, after };
  });
  assert.equal(out.before.stored, null, 'the suite starts with no remembered language');
  assert.deepEqual(out.before.pressed, ['en'], 'English is what the fixture browser gets');
  assert.equal(out.seen.title, 'Derja', 'the fourth button names the language it selects');
  assert.equal(out.after.stored, 'derja', 'choosing Derja is remembered');
  assert.equal(out.after.resolved, 'derja', 'and becomes the language in force');
  assert.deepEqual(out.after.pressed, ['derja'], 'the control shows the choice');
  assert.equal(out.after.htmlLang, 'derja', 'the document declares the language it is in');
  assert.equal(out.after.dir, 'rtl', 'Derja reads right to left like Arabic');
  assert.equal(out.after.pickerDir, 'rtl');
  assert.equal(out.after.label, derja['tier.planning_label'], 'the tier control speaks Derja');
  assert.equal(out.after.title, derja['tier.planning_title']);
  assert.equal(out.after.notice, derja['tier.coding_on']);
  assert.notEqual(out.after.notice, en['tier.coding_on'], 'Derja is not English with a label');
  assert.deepEqual(out.after.explicit, ['en', 'fr'], 'an explicit tag beats the remembered one');
}

// The whole document mirrors when Arabic or Derja is chosen — the paragraph direction, not
// only the meter the earlier checks cover.
export async function verifyPageDirection(page, bundle) {
  const out = await page.evaluate(() => {
    const stored = localStorage.getItem('mosh-desk-language');
    const before = { lang: document.documentElement.lang, dir: document.documentElement.dir };
    setUiLanguage('ar');
    const ar = { dir: document.documentElement.dir, lang: document.documentElement.lang };
    setUiLanguage('en');
    const en = { dir: document.documentElement.dir, lang: document.documentElement.lang };
    document.documentElement.lang = before.lang;
    document.documentElement.dir = before.dir;
    if (stored) localStorage.setItem('mosh-desk-language', stored);
    else localStorage.removeItem('mosh-desk-language');
    renderLanguagePicker();
    return { ar, en, direction: I18N.direction };
  });
  assert.equal(out.direction.ar, 'rtl');
  assert.equal(out.direction.derja, 'rtl');
  assert.equal(out.direction.en, 'ltr');
  assert.deepEqual(out.ar, { dir: 'rtl', lang: 'ar' });
  assert.deepEqual(out.en, { dir: 'ltr', lang: 'en' });
}
