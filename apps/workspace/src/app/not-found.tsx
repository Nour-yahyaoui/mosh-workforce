export default function NotFound() {
  return (
    <main style={{ padding: '64px 24px', maxWidth: 560, margin: '0 auto' }}>
      <h1 style={{ fontSize: '32px', marginBottom: 12 }}>Nothing here</h1>
      <p style={{ color: 'var(--ink-soft)', marginBottom: 20 }}>
        That address is not part of the workspace.
      </p>
      <a href="/">Back to the workspace</a>
    </main>
  )
}
