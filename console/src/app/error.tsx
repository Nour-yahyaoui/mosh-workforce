'use client'

// Last-resort error boundary for the console shell. Keeps a broken view from
// blanking the page and offers a reload.
export default function Error({
  error,
  reset,
}: {
  error: Error & { digest?: string }
  reset: () => void
}) {
  return (
    <div
      style={{
        display: 'grid',
        placeItems: 'center',
        height: '100vh',
        padding: 24,
        background: '#0d1117',
        color: '#e6edf3',
        fontFamily: '-apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif',
      }}
    >
      <div
        style={{
          maxWidth: 520,
          width: '100%',
          padding: 20,
          background: '#161b22',
          border: '1px solid #f87171',
          borderRadius: 14,
        }}
      >
        <h1 style={{ fontSize: 15, letterSpacing: 1.5, textTransform: 'uppercase', color: '#f87171' }}>
          Console error
        </h1>
        <p style={{ fontSize: 13, color: '#8b949e', margin: '10px 0 16px', lineHeight: 1.6 }}>
          {error.message || 'Something went wrong while rendering the console.'}
        </p>
        <button
          onClick={reset}
          style={{
            padding: '9px 15px',
            border: 'none',
            borderRadius: 10,
            fontWeight: 700,
            fontSize: 13,
            cursor: 'pointer',
            background: '#2dd4bf',
            color: '#062e28',
          }}
        >
          Try again
        </button>
      </div>
    </div>
  )
}
