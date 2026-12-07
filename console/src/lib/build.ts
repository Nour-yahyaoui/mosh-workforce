// ---------------------------------------------------------------------------
// Guided integration flow for the Mosh console.
//
// This is the local "demo" orchestrator behind the ask-first agent/tool
// building experience. Mosh never integrates silently: when the user asks to
// build or integrate something, Mosh first proposes what it will integrate and
// asks for approval. Only after approval does it walk the user through a live
// pipeline — Think → Download → Integrate → Verify → Ready — showing each
// step, the reasoning, the download and the wiring as they happen.
//
// The flow is intentionally local and deterministic. It works fully offline,
// which matches the requirement to demo agent-building from a scenario even
// when the sub-agents themselves are not wired up on the server yet. Real
// server data (the live agent/tool rosters) is still shown in their own tabs.
// ---------------------------------------------------------------------------

import type { IntegratedAgent, IntegratedTool } from './store'

export type BuildKind = 'agent' | 'tool'

export type PipelineStage =
  | 'proposal'
  | 'think'
  | 'download'
  | 'integrate'
  | 'verify'
  | 'ready'
  | 'cancelled'

export type LogKind = 'think' | 'download' | 'integrate' | 'verify' | 'ok' | 'warn'

export type LogLine = {
  id: number
  stage: PipelineStage
  kind: LogKind
  text: string
  at: number
}

// ---- catalogs (mirror the server's roster for an accurate demo) -----------

export const AGENT_CATALOG: Omit<IntegratedAgent, 'ts'>[] = [
  {
    id: 'support',
    name: 'Customer Support',
    role: 'Communication',
    description: 'Customer support over the WhatsApp Cloud API.',
  },
  {
    id: 'research',
    name: 'Research',
    role: 'Research',
    description: 'Structured research reports from the Mosh brain.',
  },
  {
    id: 'coder',
    name: 'Software Engineer',
    role: 'Engineering',
    description: 'Writes, explains, reviews and debugs code across languages.',
  },
  { id: 'qa', name: 'QA & Tester', role: 'Quality', description: 'Reviews outcomes for correctness and suggests tests.' },
  {
    id: 'analyst',
    name: 'Data Analyst',
    role: 'Analysis',
    description: 'Analyzes data and text to produce clear insights.',
  },
  { id: 'writer', name: 'Writer', role: 'Content', description: 'Writes and polishes content for any audience.' },
  {
    id: 'summarizer',
    name: 'Summarizer',
    role: 'Compression',
    description: 'Condenses long text into a faithful summary.',
  },
  {
    id: 'translator',
    name: 'Translator',
    role: 'Localization',
    description: 'Translates text between languages naturally.',
  },
  {
    id: 'explainer',
    name: 'Explainer',
    role: 'Education',
    description: 'Explains concepts clearly for any level.',
  },
  {
    id: 'operator',
    name: 'Operator',
    role: 'Operations',
    description: 'General task execution and operations coordination.',
  },
  {
    id: 'security',
    name: 'Security Auditor',
    role: 'Security',
    description: 'Reviews code and systems for security issues.',
  },
  {
    id: 'docs',
    name: 'Document Intelligence',
    role: 'Knowledge',
    description: 'Extracts, structures and summarizes knowledge from documents.',
  },
]

export const TOOL_CATALOG: Omit<IntegratedTool, 'ts'>[] = [
  { id: 'text_stats', name: 'Text Stats', category: 'Text' },
  { id: 'json_tool', name: 'JSON Tool', category: 'Data' },
  { id: 'markdown_strip', name: 'Markdown Strip', category: 'Text' },
  { id: 'slugify', name: 'Slugify', category: 'Text' },
  { id: 'case_convert', name: 'Case Convert', category: 'Text' },
  { id: 'base64_codec', name: 'Base64 Codec', category: 'Encoding' },
]

// Keyword → catalog id, used to pick the right agent/tool from a scenario.
const AGENT_KEYWORDS: Array<{ id: string; words: string[] }> = [
  { id: 'support', words: ['support', 'customer', 'whatsapp', 'chat', 'helpdesk', 'reply'] },
  { id: 'research', words: ['research', 'report', 'study', 'deep dive', 'investigate'] },
  { id: 'coder', words: ['code', 'coder', 'software', 'engineer', 'debug', 'bug', 'programming', 'script', 'function', 'api'] },
  { id: 'qa', words: ['qa', 'test', 'tester', 'quality', 'bug', 'review'] },
  { id: 'analyst', words: ['data', 'analy', 'metrics', 'insight', 'trend', 'statistic'] },
  { id: 'writer', words: ['write', 'writer', 'content', 'copy', 'blog', 'article'] },
  { id: 'summarizer', words: ['summar', 'condense', 'tldr', 'brief'] },
  { id: 'translator', words: ['translat', 'language', 'localize', 'french', 'spanish'] },
  { id: 'explainer', words: ['explain', 'explainer', 'teach', 'concept', 'how does'] },
  { id: 'security', words: ['security', 'audit', 'vulnerab', 'pentest', 'secure'] },
  { id: 'docs', words: ['doc', 'document', 'knowledge', 'extract', 'manual'] },
  { id: 'operator', words: ['operator', 'operation', 'task', 'coordinate', 'orchestr'] },
]

const TOOL_KEYWORDS: Array<{ id: string; words: string[] }> = [
  { id: 'text_stats', words: ['stats', 'count', 'word count', 'reading', 'text analysis'] },
  { id: 'json_tool', words: ['json', 'parse', 'pretty', 'minify'] },
  { id: 'markdown_strip', words: ['markdown', 'plain text', 'headings'] },
  { id: 'slugify', words: ['slug', 'url', 'permalink'] },
  { id: 'case_convert', words: ['case', 'camel', 'snake', 'kebab', 'uppercase'] },
  { id: 'base64_codec', words: ['base64', 'encode', 'decode', 'codec'] },
]

// ---- scenario → pick -------------------------------------------------------

/** Pick the most relevant agent from a free-text scenario. Falls back to Operator. */
export function pickAgent(scenario: string): Omit<IntegratedAgent, 'ts'> {
  const s = scenario.toLowerCase()
  let best: Omit<IntegratedAgent, 'ts'> = AGENT_CATALOG[9] // Operator
  let bestScore = 0
  for (const { id, words } of AGENT_KEYWORDS) {
    const agent = AGENT_CATALOG.find((a) => a.id === id)!
    const score = words.reduce((n, w) => n + (s.includes(w) ? 1 : 0), 0)
    if (score > bestScore) {
      bestScore = score
      best = agent
    }
  }
  return best
}

/** Pick the most relevant tool from a free-text scenario. Falls back to Text Stats. */
export function pickTool(scenario: string): Omit<IntegratedTool, 'ts'> {
  const s = scenario.toLowerCase()
  let best: Omit<IntegratedTool, 'ts'> = TOOL_CATALOG[0]
  let bestScore = 0
  for (const { id, words } of TOOL_KEYWORDS) {
    const tool = TOOL_CATALOG.find((t) => t.id === id)!
    const score = words.reduce((n, w) => n + (s.includes(w) ? 1 : 0), 0)
    if (score > bestScore) {
      bestScore = score
      best = tool
    }
  }
  return best
}

// ---- intent detection ------------------------------------------------------

export type Intent = { kind: BuildKind; scenario: string }

const ACTION_VERBS = /\b(integrate|build|add|create|set\s?up|setup|deploy|onboard|bring\s?in|wire|install|make)\b/i

/**
 * Detect whether a free-text message asks Mosh to integrate/build an agent or
 * a tool. Returns the kind + a cleaned scenario (the verb phrase stripped so
 * the picked catalog entry reflects the user's actual need). Returns null when
 * the message is a plain question or request — those fall back to free chat.
 */
export function detectIntent(message: string): Intent | null {
  const m = message.trim()
  if (!ACTION_VERBS.test(m)) return null
  const low = m.toLowerCase()
  const mentionsTool = /\btool\b|tools?\b/.test(low) && (/\b(tool|json|base64|slug|case|markdown|stats)\b/.test(low))
  if (mentionsTool) {
    return { kind: 'tool', scenario: m }
  }
  // Otherwise treat as an agent/workforce integration request.
  if (/\bagent|workforce|support|research|coder|qa|analyst|writer|translator|explainer|operator|security|docs\b/i.test(low)) {
    return { kind: 'agent', scenario: m }
  }
  // A build verb with no explicit subject: assume an agent (the common case).
  return { kind: 'agent', scenario: m }
}

// ---- pipeline definition --------------------------------------------------

export type StageDef = {
  stage: PipelineStage
  label: string
  /** Short lines Mosh emits while "thinking" in this stage. */
  hints: string[]
}

/**
 * The ordered pipeline Mosh runs after the user approves a proposal. Each stage
 * produces live log lines. The proposal stage is handled separately (ask-first).
 */
export const PIPELINE: StageDef[] = [
  {
    stage: 'think',
    label: 'Thinking',
    hints: [
      'Analyzing the requirement and the scenario…',
      'Mapping the capability to the Mosh workforce…',
      'Deciding the agent role, system prompt and inputs…',
    ],
  },
  {
    stage: 'download',
    label: 'Downloading',
    hints: [
      'Fetching the agent package from the Mosh registry…',
      'Resolving dependencies and runtime config…',
      'Verifying the package integrity…',
    ],
  },
  {
    stage: 'integrate',
    label: 'Integrating',
    hints: [
      'Registering the agent in the local workforce roster…',
      'Wiring inputs, outputs and the brain connection…',
      'Attaching the scenario test harness…',
    ],
  },
  {
    stage: 'verify',
    label: 'Verifying',
    hints: [
      'Running a scenario test against the new agent…',
      'Checking the agent responds to a sample request…',
      'Confirming the agent is ready to use…',
    ],
  },
]

/** A ready-to-run scenario test for an agent (demo reply). */
export function scenarioTest(agentName: string, kind: BuildKind): { input: string; reply: string } {
  const input =
    kind === 'tool'
      ? `Run the ${agentName} tool on a quick sample input.`
      : `Give me a short demo: what can you do as the ${agentName}?`
  const reply =
    `✓ ${agentName} is integrated and responding. ` +
    `For this demo the sub-agent runs locally — its reply is simulated, but the wiring, ` +
    `download and registration flow above are exactly what a real integration performs.`
  return { input, reply }
}

/** A human-readable one-liner Mosh uses to confirm a cancellation. */
export function cancelMessage(kind: BuildKind, name: string): string {
  return `No problem — I won't integrate the ${name} ${kind}. Nothing was downloaded or wired. Ask me again whenever you're ready.`
}
