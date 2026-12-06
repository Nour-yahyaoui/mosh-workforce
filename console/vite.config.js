import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// Local control console. Proxies API calls to the Mosh server so the browser
// never needs to reach the server directly (avoids any origin/mixed-content
// issues). The /api prefix is forwarded verbatim to the configured server.
export default defineConfig({
  plugins: [vue()],
  server: {
    host: '0.0.0.0',
    port: 5173,
    // Allow the live-preview host ({port}-{sandboxId}.e2b.app) alongside
    // localhost. localhost is always allowed by Vite; this adds the e2b.app
    // suffix so the proxied preview origin is accepted too.
    allowedHosts: ['.e2b.app'],
    // The server URL is chosen at runtime by the user, so we do NOT hard-code
    // a proxy target here. Instead, requests go straight to the configured
    // URL (CORS on the server is permissive). This keeps the console usable
    // against any server URL without rebuilding.
  },
  preview: {
    host: '0.0.0.0',
    port: 4173,
  },
})
