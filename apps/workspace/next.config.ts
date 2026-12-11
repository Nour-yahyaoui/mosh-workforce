import type { NextConfig } from 'next'

// The workspace is a thin client over `mosh-desk`.
//
// Every browser request goes to this app's own `/desk/*`, which is a route handler that forwards
// server-side. It is not an optimisation: the desk refuses a write whose `Origin` is not its own,
// so a browser calling the desk directly from port 3200 would be refused before any handler ran.
// Proxying makes every desk call same-origin from the desk's point of view, and it means the
// desk's token never reaches the browser.
//
// `allowedDevOrigins` lets the dev server accept the sandbox live-preview host
// ({port}-{sandboxId}.e2b.app); without it Next 16 refuses the proxied preview's assets.
const nextConfig: NextConfig = {
  reactStrictMode: true,
  poweredByHeader: false,
  // Next 16 refuses dev resources (HMR, the client manifest) to any origin not listed here, and an
  // unlisted origin stalls hydration rather than erroring visibly — the page renders and nothing
  // works. `127.0.0.1` and `localhost` are both listed because a browser treats them as different
  // origins and people type both; the wildcard covers the sandbox preview host.
  allowedDevOrigins: ['*.e2b.app', '127.0.0.1', 'localhost'],
  agentRules: false,
  // The dev-mode badge sits bottom-left, exactly where the rail's Settings button is, and it is
  // part of the UI a person sees. It earns its keep in a bare prototype and not in a surface.
  devIndicators: false,
  experimental: { agentUpgrade: false },
}

export default nextConfig
