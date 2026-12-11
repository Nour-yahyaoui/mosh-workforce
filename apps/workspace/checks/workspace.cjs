// End-to-end checks for the workspace, in a real browser against a mock desk.
//
// Run: node checks/workspace.cjs   (with the mock desk and `next dev` already running)
//
// These check the four things that were reported broken on the old surface, plus the one that
// would be worse than any of them — a page that renders the wrong thing and says nothing:
//
//   1. the copy button does not change label while an answer streams;
//   2. a produced page opens in the preview by itself;
//   3. the preview frame actually loads the page (not an empty box);
//   4. the stream ends and the button returns to "Copy".
//
// A check that only asserted "no console errors" would have passed on the old surface.

// Run with `require` resolved against `.cache/ui-tests`, the same way the desk's own browser check
// does: that directory is where CI installs Playwright, and it is git-ignored.
const { createRequire } = require('node:module')
const fs = require('node:fs')
const path = require('node:path')
// `__dirname` is only absolute when node is given an absolute script path; `path.resolve` on it
// would otherwise resolve against the wrong directory. `fs.realpathSync` always gives the file's
// own directory, whatever the cwd or the way it was invoked.
// Walk up from this file to the first directory that actually holds
// `.cache/ui-tests/node_modules`. The repo's own desk checks live at
// `apps/desk/tests/*.mjs`, so the depth is one segment different — a hardcoded
// `../../../` is right for one of them and silently wrong for the other.
function toolsDir(start) {
  let dir = start
  for (let depth = 0; depth < 8; depth += 1) {
    const candidate = path.join(dir, '.cache', 'ui-tests')
    if (fs.existsSync(path.join(candidate, 'package.json'))) return candidate
    const parent = path.dirname(dir)
    if (parent === dir) break
    dir = parent
  }
  throw new Error(`could not find .cache/ui-tests above ${start}`)
}

const here = path.dirname(path.resolve(__filename))
const tools = toolsDir(here)
const requireTools = createRequire(path.join(tools, 'package.json'))
const { chromium } = requireTools('playwright-core')
const ChromiumModule = requireTools('@sparticuz/chromium')
const chromiumBin = ChromiumModule.default ?? ChromiumModule

// The sandbox has no system NSS libraries. `@sparticuz/chromium` ships the AL2023 runtime the
// browser needs; inflating it and pointing the loader at it is what the desk's own check does, and
// without it Chromium exits 127 before a single assertion runs.
//
// `inflate` lives on the *module*, not on its default export, and it is async — checking
// `Chromium.inflate` finds nothing and silently skips this, which is how the first attempt at this
// check failed.
async function prepareChromium() {
  if (process.platform !== 'linux' || typeof ChromiumModule.inflate !== 'function') return
  const archive = path.resolve(
    path.dirname(requireTools.resolve('@sparticuz/chromium')),
    '../bin/al2023.tar.br',
  )
  await ChromiumModule.inflate(archive)
  process.env.LD_LIBRARY_PATH = ['/tmp/al2023/lib', process.env.LD_LIBRARY_PATH]
    .filter(Boolean)
    .join(':')
}

const BASE = process.env.WORKSPACE_URL || 'http://127.0.0.1:3200'
const results = []

function check(name, ok, detail = '') {
  results.push({ name, ok, detail })
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ` — ${detail}` : ''}`)
}

async function main() {
  await prepareChromium()
  const executablePath = await chromiumBin.executablePath()
  const browser = await chromium.launch({
    executablePath,
    args: [...chromiumBin.args, '--no-sandbox', '--disable-dev-shm-usage'],
  })
  const context = await browser.newContext({
    viewport: { width: 1440, height: 900 },
    // `navigator.clipboard.writeText` is refused without this, and a refused write means the
    // button correctly shows nothing — a failure that looks like a bug in the button.
    permissions: ['clipboard-read', 'clipboard-write'],
  })
  const page = await context.newPage()

  const consoleErrors = []
  page.on('console', (message) => {
    if (message.type() === 'error') consoleErrors.push(message.text())
  })
  page.on('pageerror', (error) => consoleErrors.push(String(error)))

  await page.goto(BASE, { waitUntil: 'domcontentloaded' })

  // The shell rendered and read the desk: the existing conversation is in the rail.
  await page.waitForSelector('.rail-item', { timeout: 20000 })
  const firstTitle = await page.textContent('.rail-item-title')
  check('the desk state reached the rail', firstTitle?.includes('Olive') ?? false, firstTitle ?? '')

  // The transcript shows the stored answer, with a rendered code block and a copy button.
  await page.waitForSelector('.turn-mosh .code-block')
  const blocks = await page.locator('.turn-mosh .code-block').count()
  check('a fenced block is rendered as code', blocks >= 1, `${blocks} block(s)`)

  // 1. The copy button: label must not change while the page sits idle, and copying must work.
  const copyLabelBefore = await page.textContent('.turn-mosh .copy-button span')
  check('the copy button starts at "Copy"', copyLabelBefore === 'Copy', copyLabelBefore ?? '')
  await page.click('.turn-mosh .copy-button')
  await page.waitForFunction(
    () => document.querySelector('.turn-mosh .copy-button span')?.textContent === 'Copied',
    null,
    { timeout: 3000 },
  )
  check('clicking copy reports "Copied"', true)
  // Wait for it to settle back, then confirm it stays put: the reported flicker was a label that
  // could not hold a value for more than a frame.
  await page.waitForFunction(
    () => document.querySelector('.turn-mosh .copy-button span')?.textContent === 'Copy',
    null,
    { timeout: 4000 },
  )
  const labels = new Set()
  for (let i = 0; i < 12; i += 1) {
    labels.add(await page.textContent('.turn-mosh .copy-button span'))
    await page.waitForTimeout(25)
  }
  check('the copy label is stable while idle', labels.size === 1, [...labels].join('/'))

  // 0. History does not hijack the screen: a conversation that already holds a finished run is
  //    shown, not previewed. (Caught on a 420px screenshot, where a preview covered the app.)
  check(
    'a past run does not open the preview on load',
    (await page.locator('.preview').count()) === 0,
    `${await page.locator('.preview').count()} panel(s)`,
  )

  // 2. Build a page: a run card appears, and the preview opens by itself once there is a page.
  await page.fill('.composer-input', 'A landing page for an olive press in Sfax')
  await page.keyboard.press('Enter')
  await page.waitForSelector('.run', { timeout: 15000 })
  check('a build turn is shown as a run', true)

  // The newest run is the one just proposed. Clicking `.run` (the first) would execute history.
  const runCard = page.locator('.run').last()
  const stageLabel = (await runCard.locator('.run-stage').textContent()) ?? ''
  check('the new run is shown as a proposal', stageLabel.toLowerCase().includes('proposed'), stageLabel)
  await runCard.locator('.primary-button').click()
  // Executing reloads the transcript from the desk, so the card that opens the panel is the
  // refetched one — which first mounted at `running`, not at `ready`, and so is allowed to open it.
  await page.waitForSelector('.preview', { timeout: 20000 })
  check('the preview opened on its own when a page was produced', true)

  // 3. The frame loads the real document, from this app's own origin.
  const frameEl = await page.waitForSelector('.preview-frame', { timeout: 10000 })
  const src = await frameEl.getAttribute('src')
  check('the frame is served by the workspace, not the desk', (src ?? '').startsWith('/preview/'), src ?? '')
  const frame = page.frameLocator('.preview-frame')
  await frame.locator('h1').waitFor({ timeout: 10000 })
  const heading = await frame.locator('h1').textContent()
  check('the framed page rendered its own content', heading?.includes('Sfax') ?? false, heading ?? '')
  // Its sibling stylesheet resolved through the same route: the page is not unstyled.
  const styled = await frame.locator('body').evaluate((el) => getComputedStyle(el).backgroundColor)
  check('the page picked up its stylesheet', styled !== 'rgba(0, 0, 0, 0)', styled)

  await page.screenshot({ path: '.cache/ui-screenshots/workspace-preview.png', fullPage: false })

  // 4. Switch to Plan and stream: the copy button must not flicker mid-answer.
  await page.click('.seg-item:nth-child(2)')
  await page.fill('.composer-input', 'What would you change about it?')
  await page.keyboard.press('Enter')

  const streamed = page.locator('.turn-mosh').last()
  await streamed.waitFor({ timeout: 15000 })
  // Sample the streaming message's own copy button while text is arriving.
  //
  // This is the reported bug's exact situation: the old surface rebuilt the button's markup on every
  // token, so a "Copied" state could not survive a frame. The check needs the button to *exist*
  // while the stream runs — a button that only appears when the answer is finished would pass this
  // without testing anything, so `samples > 0` is part of the assertion.
  const seen = new Set()
  let samples = 0
  for (let i = 0; i < 25; i += 1) {
    const label = await streamed.locator('.copy-button span').first().textContent().catch(() => null)
    if (label) {
      seen.add(label)
      samples += 1
    }
    await page.waitForTimeout(30)
  }
  check(
    'the copy button exists and keeps one label while the answer streams',
    samples > 0 && seen.size === 1,
    `${samples} sample(s), labels: ${[...seen].join('/') || 'none'}`,
  )

  // Wait for the answer itself, not for the composer's hint: the hint is a derived label and read
  // the wrong element in the previous version of this check, so it passed while the stream was
  // still arriving and then asserted against an empty turn.
  // The whole answer has to be *on screen*, in a Mosh turn, after the stream ended — not just
  // present in the mock's memory. This is the assertion that caught the streamed text being
  // cleared a frame before the refetched transcript carried it.
  await page.waitForFunction(
    () => {
      const turns = Array.from(document.querySelectorAll('.turn-mosh'))
      const hit = turns.some((turn) =>
        turn.textContent?.includes('Open the preview to see it rendered'),
      )
      const idle = !document.querySelector('.composer-hint')?.textContent?.includes('working')
      return hit && idle
    },
    null,
    { timeout: 30000 },
  )
  await page.waitForFunction(
    () => !document.querySelector('.composer-hint')?.textContent?.includes('working'),
    null,
    { timeout: 30000 },
  )
  // Wait for the text to reach the DOM before reading it: `waitForFunction` above waits for the
  // answer, this waits for React to commit it.
  await page.waitForSelector('.turn-mosh:has-text("Open the preview")', { timeout: 30000 }).catch(() => {})

  // The streamed answer landed in the transcript. A "plan" turn goes to a new conversation only
  // when none is active, so the answer is the last Mosh turn in whichever chat is on screen.
  const last = page.locator('.turn-mosh').last()
  const finalText = await last.textContent()
  check(
    'the stream finishes with the whole answer',
    finalText?.includes('Open the preview') ?? false,
    (finalText ?? '').slice(-80),
  )

  await page.screenshot({ path: '.cache/ui-screenshots/workspace-streamed.png', fullPage: false })

  // The dark room, because a theme that is never looked at is a theme that is broken.
  await page.emulateMedia({ colorScheme: 'dark' })
  await page.screenshot({ path: '.cache/ui-screenshots/workspace-dark.png', fullPage: false })

  // No uncaught error anywhere: a React hydration warning here would explain a flicker later.
  check(
    'no console errors',
    consoleErrors.length === 0,
    consoleErrors.slice(0, 3).join(' | '),
  )

  await browser.close()
  const failed = results.filter((r) => !r.ok)
  console.log(`\n${results.length - failed.length}/${results.length} checks passed`)
  process.exit(failed.length === 0 ? 0 : 1)
}

main().catch((error) => {
  console.error('checks could not run:', error)
  process.exit(1)
})
