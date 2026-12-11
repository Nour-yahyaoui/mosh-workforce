// Does a write survive the hop from this app to the desk?
//
// The reported bug was a banner reading "Same-origin account request required" over a build that
// had just run: the desk refused every write this surface made, because this handler forwarded
// none of the headers the desk's gate reads. It is worth a check of its own, and one that needs no
// browser, because the question is entirely about headers on an internal request.
//
// The subject is the real `forward()` — imported from `src/lib/desk.ts`, not copied — and the
// judge is the desk's own rule (`apps/desk/src/auth.rs`, `write_allowed`), restated here:
//
//   accept when `Origin` == the desk's origin
//   accept when there is no `Origin` at all AND `Sec-Fetch-Site: same-origin`
//   refuse otherwise
//
// Run with Node's type stripping (Node 22+):
//
//   node --experimental-strip-types apps/workspace/checks/write-gate.mjs
//
// `MOSH_DESK_URL` is pointed at a server in this file, so `deskBase()` — and therefore the origin
// `forward()` sends — is that server's address, exactly as it would be the desk's in production.

import http from 'node:http'

process.env.MOSH_DESK_URL = ''

const received = []
const desk = http.createServer((req, res) => {
  received.push(req.headers)
  res.writeHead(200, { 'content-type': 'application/json' })
  res.end('{}')
})
await new Promise((resolve) => desk.listen(0, '127.0.0.1', resolve))
const { port } = desk.address()
// `deskBase()` reads the variable at call time, so setting it after import is enough.
process.env.MOSH_DESK_URL = `http://127.0.0.1:${port}`

const { forward } = await import('../src/lib/desk.ts')

const deskOrigin = `http://127.0.0.1:${port}`
const allowed = (headers) =>
  headers.origin === deskOrigin ||
  (headers.origin === undefined && headers['sec-fetch-site'] === 'same-origin')

/** One request as Next hands it to a route handler. */
function request(headers, method = 'POST') {
  return {
    method,
    headers: new Headers(headers),
    nextUrl: { search: '', protocol: 'http:' },
    signal: undefined,
  }
}

/** A browser on this app's own origin, posting to `/desk/api/desk/...`. */
const own = { host: 'localhost:3200', 'content-type': 'application/json' }

const cases = [
  // The bug: this was refused, and the desk said "Same-origin account request required".
  ['a write from this app’s own page', request({ ...own, origin: 'http://localhost:3200', 'sec-fetch-site': 'same-origin' }), true],
  // A same-origin form or navigation sends no `Origin` at all.
  ['a same-origin write with no Origin', request(own), true],
  // Everything below is a page on another origin using a visitor's browser. All four have to be
  // refused, and refusal here means "forward nothing the desk would read as permission".
  ['a write from another site', request({ ...own, origin: 'https://evil.example', 'sec-fetch-site': 'cross-site' }), false],
  ['a cross-site navigation', request({ ...own, 'sec-fetch-site': 'cross-site' }), false],
  ['a forged Origin', request({ ...own, origin: 'https://evil.localhost:3200' }), false],
  ['another port on this host', request({ ...own, origin: 'http://localhost:3201', 'sec-fetch-site': 'same-origin' }), false],
]

let failures = 0
for (const [label, req, expectAllowed] of cases) {
  const before = received.length
  await forward(req, '/api/desk/chats/x/send', '{}')
  const headers = received[before] ?? {}
  const ok = allowed(headers)
  const passed = ok === expectAllowed
  if (!passed) failures += 1
  const seen = `origin=${headers.origin ?? '—'} sec-fetch-site=${headers['sec-fetch-site'] ?? '—'}`
  console.log(`  ${passed ? 'ok  ' : 'FAIL'}  ${label.padEnd(32)} ${seen.padEnd(52)} ${ok ? 'accept' : 'refuse'}`)
}

// A read is not a write: it carries no permission, and adding one would be a lie about a request
// nobody is judging.
{
  const before = received.length
  await forward(request({ ...own, origin: 'http://localhost:3200' }, 'GET'), '/api/desk/state')
  const headers = received[before] ?? {}
  const clean = headers.origin === undefined && headers['sec-fetch-site'] === undefined
  if (!clean) failures += 1
  console.log(`  ${clean ? 'ok  ' : 'FAIL'}  ${'a read carries no origin'.padEnd(32)} origin=${headers.origin ?? '—'} sec-fetch-site=${headers['sec-fetch-site'] ?? '—'}`)
}

desk.close()
console.log(failures ? `\n${failures} of ${cases.length + 1} wrong` : `\n${cases.length + 1}/${cases.length + 1} correct`)
process.exit(failures ? 1 : 0)
