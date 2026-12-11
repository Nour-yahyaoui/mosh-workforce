// Does the workspace tell a signed-out person to sign in, and can they?
//
// The reported bug: a desk with accounts answering `401 {"error":"Continue with GitHub"}` was shown
// as "Cannot reach the desk" — a sentence about a process, for a problem that has a button.
const { createRequire } = require('node:module')
const path = require('node:path')
const r = createRequire(path.join('/home/user/mosh-workforce/.cache/ui-tests', 'package.json'))
const { chromium } = r('playwright-core')
const M = r('@sparticuz/chromium')
const C = M.default || M
const OUT = '/home/user/mosh-workforce/.cache/shots'
const BASE = process.env.WORKSPACE_URL || 'http://127.0.0.1:3200'

let pass = 0
let fail = 0
function check(name, ok, detail = '') {
  if (ok) pass += 1
  else fail += 1
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ` — ${detail}` : ''}`)
}

;(async () => {
  const archive = path.resolve(path.dirname(r.resolve('@sparticuz/chromium')), '../bin/al2023.tar.br')
  await M.inflate(archive)
  process.env.LD_LIBRARY_PATH = '/tmp/al2023/lib'
  const browser = await chromium.launch({
    executablePath: await C.executablePath(),
    args: [...C.args, '--no-sandbox'],
    headless: true,
  })
  const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 }, colorScheme: 'dark' })
  const page = await ctx.newPage()

  await page.goto(BASE, { waitUntil: 'load' })
  await page.waitForTimeout(1500)

  const banner = (await page.locator('.banner').textContent()) || ''
  check('a signed-out desk asks the person to sign in', banner.includes('Sign in'), banner.trim().slice(0, 80))
  check('it does not claim the desk is unreachable', !banner.includes('Cannot reach'), banner.trim().slice(0, 80))
  const link = page.locator('.banner a', { hasText: 'Continue with GitHub' })
  check('the banner offers Continue with GitHub', (await link.count()) === 1)
  // The door itself, not just the banner: an empty signed-out screen must not be a dead end.
  const door = page.locator('.welcome-cta', { hasText: 'Continue with GitHub' })
  check('the empty screen offers the same door', (await door.count()) === 1)
  check(
    'the composer is not offered to someone who cannot send',
    (await page.locator('.composer-input').count()) === 0,
  )
  await page.screenshot({ path: `${OUT}/signin-banner.png` })

  // The button must actually work: desk → provider → back here → desk session adopted here.
  await link.click()
  await page.waitForLoadState('load')
  await page.waitForTimeout(2500)
  const afterBanner = (await page.locator('.banner').count()) === 0
  check('signing in dismisses the banner', afterBanner)
  const title = await page.textContent('.main-title h1').catch(() => '')
  check('the signed-in workspace renders', (await page.locator('.composer-input').count()) === 1, title)
  check('the rail knows the desk answered', (await page.locator('.rail').count()) === 1)

  // Settings must offer a way back out, now that there is a session.
  await page.click('.rail-foot-button')
  await page.waitForTimeout(600)
  const signOut = page.locator('.danger-row button', { hasText: 'Sign out' })
  check('settings offers Sign out once signed in', (await signOut.count()) === 1)
  await page.screenshot({ path: `${OUT}/signin-settings.png` })

  await signOut.click()
  await page.waitForTimeout(2500)
  const backToSignIn = (await page.locator('.banner').textContent().catch(() => '')) || ''
  check('signing out returns to the sign-in banner', backToSignIn.includes('Sign in'), backToSignIn.trim().slice(0, 60))

  await browser.close()
  console.log(`\n${pass}/${pass + fail} checks passed`)
  process.exit(fail ? 1 : 0)
})()
