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
    const meter = document.getElementById('tier-meter');
    const text = document.getElementById('tier-meter-text');
    const original = { hidden: meter.hidden, mode: selectedMode() };
    const out = { startupMode: selectedMode(), modes: [...document.querySelectorAll('.mode-option')].map((b) => b.dataset.mode) };
    const quota = { percent_used: 34, remaining: 2, allowance: 3, resets_at: '00:00' };
    const spent = { percent_used: 100, remaining: 0, allowance: 3, resets_at: '00:00' };
    // A plan is the default, and it hides the coding meter: the allowance is not spent by talking.
    renderTierMeter(quota, 'ar-TN');
    out.planMeterHidden = meter.hidden;
    setMode('build', 'ar-TN');
    renderTierMeter(quota, 'ar-TN');
    out.ar = { meterVisible: !meter.hidden, meterLeft: text.textContent, meterDir: text.dir };
    renderTierMeter(spent, 'ar-TN');
    out.ar.meterSpent = text.textContent;
    out.ar.labels = [...document.querySelectorAll('.mode-option')].map((b) => b.textContent);
    out.ar.modeDir = document.querySelector('.mode-option').dir;
    out.ar.notices = [uiText('tier.coding_on', 'ar-TN'), uiText('tier.planning_on', 'ar-TN')];
    out.ar.unknown = uiText('tier.no_such_key', 'ar-TN');
    out.ar.planHint = uiText('mode.plan_hint', 'ar-TN');
    out.ar.buildHint = uiText('mode.build_hint', 'ar-TN');
    out.mirror = {
      arTag: uiLanguage('ar-TN'),
      frTag: uiLanguage('fr-FR'),
      deTag: uiLanguage('de-DE'),
      frPlan: uiText('mode.plan', 'fr-FR'),
      frDir: uiDirection('fr-FR'),
      arDir: uiDirection('ar-TN'),
      enTitle: uiText('tier.heavy_title', 'en'),
    };
    document.querySelectorAll('.mode-option').forEach((b) => { b.dir = ''; });
    setMode(original.mode);
    meter.hidden = original.hidden;
    text.textContent = '';
    text.removeAttribute('dir');
    return out;
  });
  // Plan is where the desk starts: a first message should get an answer, not an install dialog.
  assert.equal(seen.startupMode, 'plan');
  assert.deepEqual(seen.modes, ['plan', 'build']);
  assert.equal(seen.planMeterHidden, true, 'a plan never shows the coding meter');
  assert.equal(seen.ar.meterVisible, true, 'build shows the meter it spends');
  // Arabic, straight from the catalogue — never a hardcoded literal.
  assert.deepEqual(seen.ar.labels, [ar['mode.plan'], ar['mode.build']]);
  assert.notEqual(seen.ar.labels[0], en['mode.plan']);
  assert.equal(seen.ar.modeDir, 'rtl');
  assert.equal(seen.ar.planHint, ar['mode.plan_hint']);
  assert.equal(seen.ar.buildHint, ar['mode.build_hint']);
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
    frPlan: bundle.catalogue.fr['mode.plan'],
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
      label: document.querySelector('.mode-option[data-mode="plan"]').textContent,
      title: document.querySelector('.mode-option[data-mode="plan"]').title,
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
  assert.equal(out.after.label, derja['mode.plan'], 'the mode control speaks Derja');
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
