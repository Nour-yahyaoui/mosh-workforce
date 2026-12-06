import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// Pompei landing page. Bind to 0.0.0.0 so the Arena live preview works.
export default defineConfig({
  plugins: [vue()],
  server: {
    host: '0.0.0.0',
    allowedHosts: ['.e2b.app']
  }
})
