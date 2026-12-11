'use client'

import { memo, useMemo } from 'react'

import { CopyButton } from './CopyButton'

/**
 * Markdown, rendered from a block list.
 *
 * Deliberately not `react-markdown`: the answers here are prose, lists, headings, tables and fenced
 * code, and the value of a parser is in what it does with a *partial* document — which is every
 * frame of a stream. This one is tolerant by construction: an unterminated fence is rendered as
 * code that is still arriving rather than as a broken paragraph, which is why an answer does not
 * visibly re-flow several times while it is written.
 *
 * It builds React elements rather than HTML strings. That is what makes `react-markdown`'s biggest
 * selling point unnecessary here: there is no `dangerouslySetInnerHTML`, so model-written text
 * cannot inject markup into this app.
 */

type Block =
  | { kind: 'p'; text: string }
  | { kind: 'h'; level: number; text: string }
  | { kind: 'ul' | 'ol'; items: string[] }
  | { kind: 'code'; lang: string; text: string; open: boolean }
  | { kind: 'quote'; text: string }
  | { kind: 'hr' }
  | { kind: 'table'; header: string[]; rows: string[][] }

const FENCE = /^```([\w+-]*)\s*$/

export function parseMarkdown(source: string): Block[] {
  const lines = source.split('\n')
  const blocks: Block[] = []
  let i = 0

  while (i < lines.length) {
    const line = lines[i]

    const fence = FENCE.exec(line.trim())
    if (fence) {
      const lang = fence[1] ?? ''
      const body: string[] = []
      i += 1
      let open = true
      while (i < lines.length) {
        if (lines[i].trim().startsWith('```')) {
          open = false
          i += 1
          break
        }
        body.push(lines[i])
        i += 1
      }
      blocks.push({ kind: 'code', lang, text: body.join('\n'), open })
      continue
    }

    if (!line.trim()) {
      i += 1
      continue
    }

    const heading = /^(#{1,4})\s+(.*)$/.exec(line)
    if (heading) {
      blocks.push({ kind: 'h', level: heading[1].length, text: heading[2] })
      i += 1
      continue
    }

    if (/^\s*([-*_])\s*\1\s*\1[\s-*_]*$/.test(line)) {
      blocks.push({ kind: 'hr' })
      i += 1
      continue
    }

    if (/^\s*>\s?/.test(line)) {
      const quoted: string[] = []
      while (i < lines.length && /^\s*>\s?/.test(lines[i])) {
        quoted.push(lines[i].replace(/^\s*>\s?/, ''))
        i += 1
      }
      blocks.push({ kind: 'quote', text: quoted.join(' ') })
      continue
    }

    // A table needs a header row and a separator of dashes; without both it is prose with pipes in
    // it, which is a thing people write.
    if (line.includes('|') && /^\s*\|?[\s:|-]+\|[\s:|-]*$/.test(lines[i + 1] ?? '')) {
      const cells = (row: string) =>
        row
          .trim()
          .replace(/^\|/, '')
          .replace(/\|$/, '')
          .split('|')
          .map((c) => c.trim())
      const header = cells(line)
      const rows: string[][] = []
      i += 2
      while (i < lines.length && lines[i].includes('|') && lines[i].trim()) {
        rows.push(cells(lines[i]))
        i += 1
      }
      blocks.push({ kind: 'table', header, rows })
      continue
    }

    if (/^\s*(?:[-*+]|\d+[.)])\s+/.test(line)) {
      const ordered = /^\s*\d+[.)]\s+/.test(line)
      const items: string[] = []
      while (i < lines.length && /^\s*(?:[-*+]|\d+[.)])\s+/.test(lines[i])) {
        items.push(lines[i].replace(/^\s*(?:[-*+]|\d+[.)])\s+/, ''))
        i += 1
      }
      blocks.push({ kind: ordered ? 'ol' : 'ul', items })
      continue
    }

    const paragraph: string[] = []
    while (
      i < lines.length &&
      lines[i].trim() &&
      !FENCE.test(lines[i].trim()) &&
      !/^#{1,4}\s/.test(lines[i]) &&
      !/^\s*(?:[-*+]|\d+[.)])\s+/.test(lines[i]) &&
      !/^\s*>\s?/.test(lines[i])
    ) {
      paragraph.push(lines[i])
      i += 1
    }
    blocks.push({ kind: 'p', text: paragraph.join(' ') })
  }

  return blocks
}

/** Inline emphasis, links and inline code — the three an answer actually uses. */
export function Inline({ text }: { text: string }) {
  const nodes = useMemo(() => {
    const out: React.ReactNode[] = []
    const pattern = /(`[^`]+`)|(\*\*[^*]+\*\*)|(\*[^*]+\*)|(\[[^\]]+\]\((https?:\/\/[^)\s]+)\))/g
    let last = 0
    let key = 0
    let match: RegExpExecArray | null
    while ((match = pattern.exec(text))) {
      if (match.index > last) out.push(text.slice(last, match.index))
      const token = match[0]
      if (token.startsWith('`')) {
        out.push(<code key={key++}>{token.slice(1, -1)}</code>)
      } else if (token.startsWith('**')) {
        out.push(<strong key={key++}>{token.slice(2, -2)}</strong>)
      } else if (token.startsWith('*')) {
        out.push(<em key={key++}>{token.slice(1, -1)}</em>)
      } else {
        const link = /\[([^\]]+)\]\((https?:\/\/[^)\s]+)\)/.exec(token)
        out.push(
          <a key={key++} href={link?.[2]} target="_blank" rel="noreferrer noopener">
            {link?.[1]}
          </a>,
        )
      }
      last = match.index + token.length
    }
    if (last < text.length) out.push(text.slice(last))
    return out
  }, [text])

  return <>{nodes}</>
}

function CodeBlock({ lang, text, open }: { lang: string; text: string; open: boolean }) {
  const lines = text.split('\n')
  return (
    <div className="code-block" data-open={open || undefined}>
      <div className="code-head">
        <span className="code-lang">{lang || 'text'}</span>
        <CopyButton text={text} />
      </div>
      <pre>
        <code>
          {lines.map((line, index) => (
            <span className="code-line" key={index}>
              {line || '\u00a0'}
              {'\n'}
            </span>
          ))}
        </code>
      </pre>
    </div>
  )
}

export const Markdown = memo(function Markdown({ source }: { source: string }) {
  const blocks = useMemo(() => parseMarkdown(source), [source])
  return (
    <div className="prose">
      {blocks.map((block, index) => {
        switch (block.kind) {
          case 'h': {
            const Tag = (`h${Math.min(block.level + 1, 4)}` as 'h2' | 'h3' | 'h4')
            return (
              <Tag key={index}>
                <Inline text={block.text} />
              </Tag>
            )
          }
          case 'p':
            return (
              <p key={index}>
                <Inline text={block.text} />
              </p>
            )
          case 'ul':
            return (
              <ul key={index}>
                {block.items.map((item, n) => (
                  <li key={n}>
                    <Inline text={item} />
                  </li>
                ))}
              </ul>
            )
          case 'ol':
            return (
              <ol key={index}>
                {block.items.map((item, n) => (
                  <li key={n}>
                    <Inline text={item} />
                  </li>
                ))}
              </ol>
            )
          case 'quote':
            return (
              <blockquote key={index}>
                <Inline text={block.text} />
              </blockquote>
            )
          case 'hr':
            return <hr key={index} />
          case 'table':
            return (
              <div className="table-wrap" key={index}>
                <table>
                  <thead>
                    <tr>
                      {block.header.map((cell, n) => (
                        <th key={n}>
                          <Inline text={cell} />
                        </th>
                      ))}
                    </tr>
                  </thead>
                  <tbody>
                    {block.rows.map((row, n) => (
                      <tr key={n}>
                        {row.map((cell, m) => (
                          <td key={m}>
                            <Inline text={cell} />
                          </td>
                        ))}
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )
          case 'code':
            return <CodeBlock key={index} lang={block.lang} text={block.text} open={block.open} />
        }
      })}
    </div>
  )
})
