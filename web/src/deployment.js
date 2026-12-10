// Where each piece of Mosh lives, written here on purpose.
//
// Two hosts, two jobs, and getting them confused produces a "Try Mosh" button that lands on a
// static page and asks a visitor to create an account on a site that cannot serve one:
//
//  - **App** — the Rust brain + desk. It renders the workspace, holds the agents, the files and
//    the preview, and owns `/auth/login` and `/auth/callback`. This is what "Try Mosh" opens.
//  - **Page** — this landing page, built by Vite and served by Vercel from `web/`.
//
// Neither address belongs in a `.env`. The page is the first thing a person meets, and a button
// that 404s because a variable was not copied onto a deployment is the worst possible first
// impression. Changing a host means editing the two lines below and the matching constants in
// `crates/mosh-security/src/deployment.rs`.
export const APP_URL = 'https://mosh-workforce.onrender.com'

// This page, for a link back or a future canonical tag. Named here so the pair is read together.
export const PAGE_URL = 'https://mosh-workforce.vercel.app'

// The full address of the workspace, so the page can show it and copy it.
export function tryMoshUrl(intent = '') {
  const base = APP_URL.replace(/\/$/, '')
  return intent ? `${base}/?intent=${encodeURIComponent(intent)}` : `${base}/`
}
