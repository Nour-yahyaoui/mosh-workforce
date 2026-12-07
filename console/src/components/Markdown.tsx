'use client'

// Shared markdown renderer for every place the console shows Mosh output:
// the chat bubble, agent replies, research reports and tool results. Mosh
// replies in markdown (headings, tables, lists, bold, code), so we render it
// rather than dumping the raw source. remark-gfm adds GitHub-flavored tables,
// which Mosh uses heavily.

import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'

export default function Markdown({ children }: { children: string }) {
  return (
    <div className="md">
      <ReactMarkdown remarkPlugins={[remarkGfm]}>{children}</ReactMarkdown>
    </div>
  )
}
