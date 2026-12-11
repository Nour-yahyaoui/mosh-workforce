import type { Metadata, Viewport } from 'next'

import '../styles/tokens.css'
import '../styles/workspace.css'

// The workspace's tab. It says what the app is, not what it is built with: a person with three
// tabs open needs to tell them apart at a glance.
export const metadata: Metadata = {
  title: 'Mosh — workforce',
  description:
    'The Mosh workspace: describe the work, watch the workforce build it, and open what it wrote.',
  icons: { icon: '/logo.png' },
}

export const viewport: Viewport = {
  width: 'device-width',
  initialScale: 1,
  themeColor: [
    { media: '(prefers-color-scheme: light)', color: '#f6f1e7' },
    { media: '(prefers-color-scheme: dark)', color: '#17130f' },
  ],
}

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  )
}
