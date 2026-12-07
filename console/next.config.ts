import type { NextConfig } from 'next'

// Local control console (Next.js App Router).
//
// - The console calls the user-configured Mosh server URL directly from the
//   browser. The server uses permissive CORS, so the console works against any
//   server URL without a proxy or rebuild.
// - `allowedDevOrigins` lets the dev server accept requests proxied through a
//   live-preview host ({port}-{sandboxId}.e2b.app) or any localhost port.
const nextConfig: NextConfig = {
  reactStrictMode: true,
  poweredByHeader: false,
  // Next.js 16 blocks cross-origin requests to dev assets by default. Allow the
  // e2b live-preview hosts so the proxied preview origin works in development.
  allowedDevOrigins: ['*.e2b.app'],
  // Don't let `next dev` write an AGENTS.md into the repo on every start.
  agentRules: false,
  experimental: {
    agentUpgrade: false,
  },
}

export default nextConfig
