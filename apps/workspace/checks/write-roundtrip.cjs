// Send a message through the workspace and check that the desk accepted the write.
//
// This is the check that would have caught a fix that did not fix anything. `#390` "fixed" the
// same-origin refusal by sending `Origin: <MOSH_DESK_URL>`, which is wrong: the desk's own origin
// for a loopback bind is `http://localhost:<port>` whatever spelling it bound to
// (`origin_for` in `apps/desk/src/boundary.rs`), because a browser files cookies per host. The
// proxy sent `http://127.0.0.1:<port>`, the desk refused it, and the banner came back.
//
// `checks/write-gate.mjs` could not see that: it asserted which headers `forward()` produced
// against a rule restated from memory. This one drives the real app against the real fixture and
// reads the answer off the wire, so a wrong guess about the desk's origin cannot pass.
//
// It also holds the line on the fixture itself: `checks/mock-desk.cjs` implements `write_allowed`
// as the desk does, including the `localhost` normalisation. A fixture easier to satisfy than the
// thing it stands in for is worse than no fixture at all.
//
// Environment: `WORKSPACE_URL` (default `http://127.0.0.1:3202`). The dev server must be pointed
// at the mock desk; CI starts both.

const { chromium: pw } = require('playwright-core')

const URL_UNDER_TEST = process.env.WORKSPACE_URL || 'http://127.0.0.1:3202'

// The package is CommonJS with a default export, so the launch options live on `.default`.
const sparticuz = require('@sparticuz/chromium').default ?? require('@sparticuz/chromium')

;(async () => {
  // The bundled Chromium is extracted to `/tmp/al2023` by `@sparticuz/chromium`, and the dynamic
  // loader has to be told where its libraries are. `signin.cjs` does the same, for the same reason.
  process.env.LD_LIBRARY_PATH ??= '/tmp/al2023/lib'
  const browser = await pw.launch({
    executablePath: await sparticuz.executablePath(),
    args: [...sparticuz.args, '--no-sandbox'],
    headless: true,
  })
  const page = await browser.newPage({ viewport: { width: 1280, height: 900 } })

  const writes = []
  page.on('response', (response) => {
    const method = response.request().method()
    if (method !== 'GET' && method !== 'HEAD' && response.url().includes('/desk/')) {
      writes.push({
        method,
        path: response.url().replace(/^https?:\/\/[^/]+/, ''),
        status: response.status(),
      })
    }
  })

  await page.goto(URL_UNDER_TEST, { waitUntil: 'networkidle', timeout: 60_000 })
  await page.waitForTimeout(800)

  // Exactly what a person does: type a request into the composer and press Enter.
  await page.locator('textarea.composer-input').first().fill('hi, make me a landing page for github')
  await page.waitForTimeout(150)
  await page.keyboard.press('Enter')
  await page.waitForTimeout(2500)

  const banner = await page.evaluate(() => {
    const visible = [...document.querySelectorAll('.banner')].find(
      (element) => getComputedStyle(element).display !== 'none',
    )
    return visible ? visible.textContent.replace(/\s+/g, ' ').trim() : null
  })

  for (const write of writes) {
    console.log(`  ${write.status}  ${write.method} ${write.path}`)
  }
  console.log(`  banner: ${banner === null ? '(none)' : JSON.stringify(banner)}`)

  const refused = writes.filter((write) => write.status === 403)
  const checks = [
    ['a write was sent', writes.length > 0],
    ['the desk accepted it', refused.length === 0],
    ['no same-origin refusal is on screen', !(banner ?? '').toLowerCase().includes('same-origin')],
  ]

  let failures = 0
  for (const [label, ok] of checks) {
    if (!ok) failures += 1
    console.log(`  ${ok ? 'ok  ' : 'FAIL'} ${label}`)
  }
  await browser.close()
  console.log(`\n${checks.length - failures}/${checks.length} correct`)
  process.exit(failures ? 1 : 0)
})().catch((error) => {
  console.error(error)
  process.exit(1)
})
