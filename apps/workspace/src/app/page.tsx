import { Workspace } from '@/components/Workspace'

// The desk's file tree is read on the server so the first paint already knows whether there is work
// to look at. It is not required: an unreachable desk renders the same shell with a banner, which
// is better than a blank page that says nothing about why it is blank.
export const dynamic = 'force-dynamic'

async function initialTree() {
  try {
    const base = (process.env.MOSH_DESK_URL ?? 'http://127.0.0.1:3000').replace(/\/+$/, '')
    const res = await fetch(`${base}/api/desk/workspace`, { cache: 'no-store' })
    if (!res.ok) return null
    return await res.json()
  } catch {
    return null
  }
}

export default async function Page() {
  const tree = await initialTree()
  return <Workspace initial={tree} />
}
