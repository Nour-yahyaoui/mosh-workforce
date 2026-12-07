// Generates 200 roadmap issues for Nour-yahyaoui/mosh-workforce.
// Each issue: title, category label (+ "roadmap"), description, acceptance criteria.
import { execFileSync } from 'node:child_process'

const REPO = 'Nour-yahyaoui/mosh-workforce'

// [label, title, description, [acceptance...]]
const ISSUES = [
  // ---- Brain & LLM Core ----
  ['brain-core', 'Multi-provider model routing with automatic fallback',
    'Route chat across multiple providers (Groq, OpenAI, Anthropic, local) and fall back automatically when one is rate-limited or errors.',
    ['Add a provider registry with health state per provider', 'Fall back to the next healthy provider on timeout/429', 'Surface the chosen provider in the console status']],
  ['brain-core', 'Per-request model selection by task complexity',
    'Pick a model per request based on estimated complexity (simple Q&A vs deep reasoning) to balance cost and quality.',
    ['Classify request complexity heuristically', 'Map complexity to a model tier', 'Allow override via request hint']],
  ['brain-core', 'Token usage and cost tracking per request',
    'Capture token usage and estimated cost for every request and surface it so usage is visible.',
    ['Record tokens in/out and cost per call', 'Aggregate per session/user', 'Show in the Usage tab']],
  ['brain-core', 'Response caching for repeated queries',
    'Cache deterministic responses (same prompt + model) to cut cost and latency for repeats.',
    ['Key cache by prompt hash + model', 'Respect no-cache for streaming/agents', 'Set a TTL and size bound']],
  ['brain-core', 'Structured JSON output enforcement',
    'Force structured JSON output for tool calls and agent handoffs instead of parsing prose.',
    ['Use a JSON mode / response format on supported providers', 'Validate against a schema', 'Repair or error clearly on invalid JSON']],
  ['brain-core', 'Retry with exponential backoff and jitter',
    'Make upstream retries robust: exponential backoff with jitter for rate limits and transient errors.',
    ['Backoff schedule with jitter', 'Respect Retry-After headers', 'Do not retry non-retryable errors']],
  ['brain-core', 'Per-provider circuit breaker',
    'Stop sending requests to a provider that is repeatedly failing until it recovers.',
    ['Track failure rate per provider', 'Open breaker after threshold', 'Half-open probe to recover']],
  ['brain-core', 'Robust SSE streaming with mid-stream recovery',
    'Handle clients disconnecting mid-stream and avoid leaking upstream connections.',
    ['Detect client disconnect and cancel upstream', 'Resume or cleanly end the stream', 'No leaked connections on abort']],
  ['brain-core', 'Key rotation health checks and auto-disable',
    'Periodically probe each Groq key and auto-disable keys that fail, so chat never hits dead keys.',
    ['Background key health probe', 'Mark dead keys and rotate them out', 'Re-enable after a cooldown']],
  ['brain-core', 'Prompt versioning and A/B testing',
    'Version system prompts and allow A/B testing prompt variants against each other.',
    ['Versioned prompt store', 'Assign a variant per request', 'Compare quality metrics per variant']],
  ['brain-core', 'Context window management with auto-compaction',
    'Automatically summarize/trim long conversation history so it fits the model context.',
    ['Compact when approaching the limit', 'Preserve recent turns verbatim', 'Summarize older turns into context']],
  ['brain-core', 'Provider latency benchmarking',
    'Benchmark provider latency and pick the fastest healthy provider per region.',
    ['Latency probe per provider', 'Rank healthy providers', 'Use the fastest within a quality floor']],

  // ---- Agent Orchestration ----
  ['orchestration', 'Goal-driven task planner',
    'Decompose a high-level goal into an ordered list of sub-tasks before execution.',
    ['Plan sub-tasks from the user goal', 'Show the plan for approval in the console', 'Execute tasks in order with status']],
  ['orchestration', 'Typed agent-to-agent handoff contracts',
    'Define explicit input/output contracts so agents can hand work to each other reliably.',
    ['Define a handoff schema per agent pair', 'Validate inputs/outputs at the boundary', 'Record handoffs in the activity log']],
  ['orchestration', 'Parallel agent execution',
    'Run independent sub-tasks in parallel to cut wall-clock time.',
    ['Identify independent tasks', 'Execute them concurrently', 'Merge results in order']],
  ['orchestration', 'Workflow dependency graphs',
    'Model multi-step agent workflows as dependency graphs with ordering and conditionals.',
    ['Graph representation of steps', 'Topological execution', 'Support branching/conditions']],
  ['orchestration', 'Agent error recovery and fallback',
    'On agent failure, retry, fall back to another agent, or escalate to a human.',
    ['Retry policy per agent', 'Fallback agent selection', 'Human escalation path']],
  ['orchestration', 'Dynamic sub-agent spawning',
    'Spawn a specialized sub-agent on demand for a sub-task instead of using a fixed roster.',
    ['Spawn an agent with a generated role/prompt', 'Run it in context', 'Return its result to the parent']],
  ['orchestration', 'Agent registry with versioning',
    'Maintain a versioned registry of agents that can be enabled, disabled, and rolled back.',
    ['Versioned agent definitions', 'Enable/disable at runtime', 'Rollback to a prior version']],
  ['orchestration', 'Per-task agent context isolation',
    'Keep each task\'s agent context isolated so parallel tasks do not leak state.',
    ['Isolated context per task', 'No cross-task history bleed', 'Cleanup after task end']],
  ['orchestration', 'Agent output schema validation',
    'Validate agent outputs against expected schemas before using them downstream.',
    ['Schema per agent output', 'Validate before handoff', 'Repair or reject with a clear error']],
  ['orchestration', 'Checkpoint and resume for long tasks',
    'Persist task state so long-running agent tasks can be resumed after a restart.',
    ['Persist step progress', 'Resume from last checkpoint', 'No duplicate work after restart']],
  ['orchestration', 'Per-task cost and time budgets',
    'Set and enforce cost/time budgets so a runaway task cannot spiral.',
    ['Budget per task', 'Abort when exceeded', 'Report what was used']],
  ['orchestration', 'Agent performance profiling',
    'Profile each agent\'s latency, token use, and success rate to find bottlenecks.',
    ['Collect per-agent metrics', 'Surface a profile view', 'Flag outliers']],
  ['orchestration', 'Human-in-the-loop approval gates',
    'Pause agent workflows for human approval before risky or irreversible actions.',
    ['Define approval-required actions', 'Pause and notify', 'Resume on approval or rejection']],
  ['orchestration', 'Agent pipeline composition',
    'Chain agents into reusable pipelines where the output of one feeds the next.',
    ['Compose pipelines from agents', 'Pass outputs between stages', 'Run pipelines as a unit']],

  // ---- Agent Factory ----
  ['agent-factory', 'Generate real agent code from the build flow',
    'Turn the ask-first build proposal into actual agent code (Rust module) instead of a demo.',
    ['Generate agent module from the proposal', 'Compile and load it', 'Wire it into the registry']],
  ['agent-factory', 'Auto-generate and run unit tests for new agents',
    'Generate and run tests for a newly built agent before registering it.',
    ['Generate test cases from the role', 'Run tests in CI', 'Block registration on failure']],
  ['agent-factory', 'Runtime registration of new agents',
    'Register a newly built agent into the live registry without a restart.',
    ['Hot-register agent at runtime', 'Available via /api/agents immediately', 'No restart needed']],
  ['agent-factory', 'Agent versioning and rollback',
    'Version built agents and support rolling back to a previous version.',
    ['Version each built agent', 'Select active version', 'Rollback restores prior behavior']],
  ['agent-factory', 'Agent capability manifest',
    'Each agent declares a capability manifest (role, inputs, outputs, tools) for discovery.',
    ['Define a manifest schema', 'Publish manifest on build', 'Use manifest for routing']],
  ['agent-factory', 'Sandboxing for generated agent code',
    'Run generated agent code in a sandbox so a bad agent cannot harm the server.',
    ['Isolate generated code execution', 'Cap resources (time/mem)', 'No access to secrets unless granted']],
  ['agent-factory', 'Agent liveness probes',
    'Health-check built agents so dead ones are reported and routed around.',
    ['Periodic probe per agent', 'Mark agents live/dead', 'Skip dead agents in routing']],
  ['agent-factory', 'Agent capability discovery for the planner',
    'Let the planner discover available agents and their capabilities to choose the right one.',
    ['Expose capabilities via API', 'Planner reads capabilities', 'Picks best-fit agent']],
  ['agent-factory', 'Agent quality scoring and auto-improve',
    'Score agent outputs and feed improvements back into the agent definition.',
    ['Score outputs on quality signals', 'Collect feedback', 'Propose improved prompts']],
  ['agent-factory', 'Agent template gallery',
    'Provide reusable agent templates (support, research, coder, etc.) to seed new builds.',
    ['Curate template definitions', 'One-click start from a template', 'Templates are versioned']],

  // ---- Tools ----
  ['tools', 'Tool schema validation with typed parameters',
    'Validate tool arguments against a typed schema before execution.',
    ['Schema per tool', 'Validate args on invoke', 'Clear errors for bad input']],
  ['tools', 'Tool versioning',
    'Version tools so changes are backward compatible and routable.',
    ['Version tool definitions', 'Route calls to a version', 'Deprecate old versions']],
  ['tools', 'Tool discovery and search',
    'Let agents search the tool registry by capability/description to find the right tool.',
    ['Search tools by keyword/capability', 'Return ranked matches', 'Use in agent planning']],
  ['tools', 'Tool sandboxing',
    'Execute tools in isolation so a misbehaving tool cannot crash the server.',
    ['Isolate tool execution', 'Cap resources', 'Return errors instead of crashing']],
  ['tools', 'Per-caller tool rate limiting',
    'Rate limit tool calls per caller to prevent abuse and runaway loops.',
    ['Limit per caller/agent', 'Return 429 when exceeded', 'Configurable limits']],
  ['tools', 'Tool result caching',
    'Cache deterministic tool results to avoid recomputing the same work.',
    ['Key cache by args hash', 'TTL and size bound', 'Skip cache for non-deterministic tools']],
  ['tools', 'Tool error taxonomy and graceful degradation',
    'Classify tool errors so agents can degrade gracefully instead of failing hard.',
    ['Define error categories', 'Map errors to recovery hints', 'Return structured errors']],
  ['tools', 'Tool permissions and authorization',
    'Gate sensitive tools behind permissions so only authorized callers can use them.',
    ['Permission per tool', 'Check before invoke', 'Deny with a clear message']],
  ['tools', 'Tool testing framework',
    'A standard harness to test tools with fixtures and edge cases.',
    ['Test runner for tools', 'Fixture-based cases', 'Run in CI']],
  ['tools', 'Tool performance budgets',
    'Track and enforce per-tool latency budgets to catch slow tools.',
    ['Measure per-tool latency', 'Flag tools over budget', 'Surface in observability']],
  ['tools', 'Dynamic tool registration',
    'Register new tools at runtime without restarting the server.',
    ['Hot-register a tool', 'Available via /api/tools immediately', 'No restart']],
  ['tools', 'Inter-tool dependency resolution',
    'Resolve and order tool calls when one tool depends on another\'s output.',
    ['Express tool dependencies', 'Order execution', 'Pass outputs between tools']],

  // ---- Memory & Persistence ----
  ['memory', 'Long-term conversation memory',
    'Persist conversation history beyond the in-memory 40-message window.',
    ['Persist history to NeonDB', 'Retrieve prior context', 'Cap and prune old history']],
  ['memory', 'Semantic search over past conversations',
    'Search past conversations by meaning, not just keyword, for recall.',
    ['Embed and store conversation snippets', 'Semantic search endpoint', 'Inject relevant memory into context']],
  ['memory', 'Knowledge base for documents',
    'Store and retrieve documents so agents can answer from a knowledge base.',
    ['Upload/index documents', 'Retrieve by query', 'Cite sources in answers']],
  ['memory', 'Per-contact WhatsApp memory',
    'Persist per-contact conversation memory so support replies stay in context across restarts.',
    ['Store per-contact history', 'Retrieve on new message', 'Cap per contact']],
  ['memory', 'Memory retention and privacy controls',
    'Let users control retention and delete stored memory per policy.',
    ['Retention policy per memory type', 'Delete on request', 'Report stored memory']],
  ['memory', 'Memory summarization for compaction',
    'Summarize old memory to keep context compact without losing key facts.',
    ['Summarize aged memory', 'Keep recent verbatim', 'Inject summaries as context']],
  ['memory', 'Structured memory: facts, preferences, entities',
    'Extract and store structured facts/preferences/entities for richer recall.',
    ['Extract structured facts', 'Store in a facts table', 'Recall by entity/preference']],
  ['memory', 'Memory conflict resolution',
    'Handle conflicting stored facts with a clear resolution strategy.',
    ['Detect conflicts', 'Resolve by recency/source', 'Preserve provenance']],
  ['memory', 'NeonDB schema migration framework',
    'Version and apply DB schema migrations safely over time.',
    ['Migration runner', 'Versioned migrations', 'Apply in order, reversible']],
  ['memory', 'DB connection pooling',
    'Pool NeonDB connections for performance and reliability.',
    ['Pool connections', 'Reuse across requests', 'Health-check the pool']],
  ['memory', 'In-memory to persistent migration path',
    'A clear path to move from in-memory storage to persistent storage.',
    ['Detect in-memory mode', 'Migrate data on first persist', 'Deprecate in-memory over time']],
  ['memory', 'Memory export and import',
    'Export and import memory/data for backup and portability.',
    ['Export memory to a file', 'Import from a file', 'Validate on import']],

  // ---- Auth & Multi-tenancy ----
  ['auth', 'Authentication and session management',
    'Add login and server-side sessions so the console is no longer anonymous-only.',
    ['Login endpoint and session store', 'Session cookie/token', 'Logout and expiry']],
  ['auth', 'API tokens / personal access tokens',
    'Issue PATs for programmatic access to the API.',
    ['Create/list/revoke tokens', 'Scoped tokens', 'Audit token use']],
  ['auth', 'Role-based access control (RBAC)',
    'Define roles and permissions for who can do what.',
    ['Roles and permission matrix', 'Enforce on endpoints', 'Admin/user/viewer roles']],
  ['auth', 'Multi-tenancy and organizations',
    'Support multiple organizations/tenants with isolated data.',
    ['Tenant isolation in storage', 'Tenant-scoped APIs', 'Per-tenant config']],
  ['auth', 'Server-side server URL config',
    'Store the server URL server-side per user instead of only in browser localStorage.',
    ['Per-user saved server URL', 'Used by the API client', 'Admin-managed default']],
  ['auth', 'Audit log of all actions',
    'Record who did what when for every mutating action, server-side.',
    ['Append-only audit log', 'Capture actor, action, target', 'Queryable audit view']],
  ['auth', 'Session expiry and renewal',
    'Expire sessions and support renewal to keep access safe.',
    ['TTL on sessions', 'Refresh mechanism', 'Revoke on demand']],
  ['auth', 'Per-agent and per-tool permission scopes',
    'Scope permissions to individual agents and tools.',
    ['Scoped permissions', 'Check on invocation', 'Per-user grants']],
  ['auth', 'OAuth / SSO integration',
    'Support OAuth/SSO so users can sign in with identity providers.',
    ['OAuth provider flow', 'Map identities to users', 'Link accounts']],
  ['auth', 'API key management UI',
    'A UI to create, rotate, and revoke API keys for the server/agents.',
    ['Manage keys in the console', 'Rotate without downtime', 'Revoke immediately']],
  ['auth', 'Anonymous/guest mode',
    'Keep a sane anonymous mode for quick local use while auth exists.',
    ['Guest session handling', 'Clear guest scope limits', 'Upgrade to full user']],
  ['auth', 'Account deletion and data export',
    'Allow users to delete accounts and export their data.',
    ['Delete account + cascade data', 'Export user data', 'Confirm irreversible actions']],

  // ---- Observability ----
  ['observability', 'Structured JSON logging',
    'Emit structured logs (JSON) for machine-readable aggregation.',
    ['JSON log output', 'Consistent fields', 'Levels configurable']],
  ['observability', 'Metrics endpoint',
    'Expose a /api/metrics endpoint with key counters and gauges.',
    ['Counters for requests/errors', 'Gauges for load', 'Uptime and latency']],
  ['observability', 'Rich health checks',
    'Make /api/health report dependency health (DB, keys, providers).',
    ['Report each dependency state', 'Detail on degraded', 'Status code reflects health']],
  ['observability', 'Distributed tracing',
    'Add trace propagation across agent/tool/LLM calls.',
    ['Trace IDs on requests', 'Span per agent/tool call', 'View traces']],
  ['observability', 'Alerting on failures and anomalies',
    'Alert when errors or anomalies exceed thresholds.',
    ['Threshold-based alerts', 'Notification channel', 'Avoid alert fatigue']],
  ['observability', 'Uptime monitoring',
    'External uptime monitoring of the API and UI.',
    ['Monitored endpoints', 'Status page', 'Notify on downtime']],
  ['observability', 'Request/response logging with redaction',
    'Log requests/responses with secrets and PII redacted.',
    ['Redact secrets/PII', 'Configurable verbosity', 'Safe defaults']],
  ['observability', 'Cost dashboard',
    'A dashboard of LLM and infra costs over time.',
    ['Aggregate cost by provider/model', 'Time series view', 'Budget alerts']],
  ['observability', 'Error reporting and aggregation',
    'Aggregate and triage errors across the system.',
    ['Group errors by signature', 'Rate and trend', 'Attach context']],
  ['observability', 'Performance dashboard',
    'A dashboard of latency and throughput over time.',
    ['p50/p95/p99 latency', 'Throughput metrics', 'Sparklines in console']],
  ['observability', 'Deployment health dashboard',
    'Show deployment/version and rollout health.',
    ['Current version/commit', 'Rollout status', 'Recent deployments']],
  ['observability', 'Backup and restore procedures',
    'Documented and automated backup/restore for persistent data.',
    ['Automated backups', 'Restore procedure', 'Restore tested']],

  // ---- Console UI ----
  ['console', 'Real-time agent status via websockets',
    'Push live agent/tool status to the console instead of polling.',
    ['Websocket connection', 'Push status changes', 'Fall back to polling']],
  ['console', 'Keyboard shortcuts',
    'Add keyboard shortcuts for common actions (send, new tab, search).',
    ['Define shortcut map', 'Focus-friendly', 'Document shortcuts']],
  ['console', 'Dark/light theme toggle',
    'Let users switch between dark and light themes.',
    ['Theme toggle', 'Persisted preference', 'Accessible contrast']],
  ['console', 'Accessibility (WCAG) audit and fixes',
    'Audit the console for WCAG compliance and fix issues.',
    ['Run an a11y audit', 'Fix critical issues', 'Keyboard and screen-reader friendly']],
  ['console', 'Mobile responsive improvements',
    'Make the console fully usable on small screens.',
    ['Responsive layout', 'Touch-friendly controls', 'Test on mobile']],
  ['console', 'Edit and resend chat messages',
    'Allow editing a sent message and resending it.',
    ['Edit user message', 'Resend with edits', 'Update history']],
  ['console', 'Server-side chat history persistence',
    'Persist chat history server-side so it survives across devices/sessions.',
    ['Save chat turns server-side', 'Load history on open', 'Per-user history']],
  ['console', 'Copy and regenerate chat replies',
    'Add copy and regenerate actions on assistant replies.',
    ['Copy reply button', 'Regenerate action', 'Keeps the turn context']],
  ['console', 'Inline agent run history',
    'Show a per-agent run history in the Agents view.',
    ['List recent runs per agent', 'Show input/output', 'Filter by agent']],
  ['console', 'Tool result visualization per tool',
    'Render tool results nicely (tables, JSON) based on the tool type.',
    ['Detect result type', 'Render tables/JSON/text', 'Consistent styling']],
  ['console', 'File uploads in the Files view',
    'Allow uploading files to the server from the Files view.',
    ['Upload endpoint + UI', 'Progress feedback', 'Handle large files']],
  ['console', 'Activity export to CSV/JSON',
    'Export the activity log as CSV or JSON.',
    ['Export buttons', 'Formatted download', 'Filtered export']],
  ['console', 'Usage charts and graphs',
    'Add charts to the Usage tab for visual usage over time.',
    ['Time-series charts', 'Breakdown by category', 'Responsive SVG/canvas']],
  ['console', 'Auto-test connection on Settings change',
    'Re-test the connection automatically when the server URL changes.',
    ['Test on change (debounced)', 'Show live result', 'No manual click needed']],

  // ---- Channels ----
  ['channels', 'WhatsApp webhook reliability and retry queue',
    'Make WhatsApp webhook handling resilient with a retry queue.',
    ['Queue inbound messages', 'Retry with backoff', 'De-duplicate redelivery']],
  ['channels', 'WhatsApp message status callbacks',
    'Handle message status callbacks to confirm delivery.',
    ['Receive status webhooks', 'Track delivery state', 'Surface in console']],
  ['channels', 'WhatsApp conversation state persistence',
    'Persist WhatsApp conversation state so context survives restarts.',
    ['Store per-contact state', 'Reload on restart', 'Cap history']],
  ['channels', 'SMS channel',
    'Add an SMS channel so Mosh can reach users by text.',
    ['SMS provider integration', 'Inbound/outbound handling', 'Channel health']],
  ['channels', 'Email channel',
    'Add an email channel for async communication.',
    ['Email send/receive', 'Threading', 'Channel abstraction']],
  ['channels', 'Slack channel',
    'Add a Slack channel so Mosh can operate in Slack.',
    ['Slack API integration', 'Mentions and DMs', 'Channel config']],
  ['channels', 'Discord channel',
    'Add a Discord channel for community interaction.',
    ['Discord API integration', 'Command handling', 'Channel config']],
  ['channels', 'Unified channel abstraction layer',
    'Abstract channels behind a unified message API so new channels are easy.',
    ['Channel interface', 'Implement per-channel adapters', 'Add a channel in one place']],
  ['channels', 'WhatsApp media message handling',
    'Handle image/voice/document messages with sensible fallbacks.',
    ['Download media', 'Process per type', 'Fallback text reply']],
  ['channels', 'WhatsApp template messages',
    'Support sending WhatsApp template messages for proactive outreach.',
    ['Template approval handling', 'Send templates', 'Localization']],
  ['channels', 'Per-channel rate limiting and fallback',
    'Rate limit per channel and fall back when one is throttled.',
    ['Limit per channel', 'Fallback channel', 'Clear errors']],
  ['channels', 'Channel health monitoring',
    'Monitor each channel\'s health and availability.',
    ['Health per channel', 'Alert on degradation', 'Status in console']],

  // ---- Research ----
  ['research', 'Web search integration',
    'Give the research agent live web search so reports use current information.',
    ['Search backend integration', 'Cite sources', 'Respect rate limits']],
  ['research', 'Citation and source extraction',
    'Extract and cite sources in research reports.',
    ['Collect source URLs', 'Format citations', 'Link sources in output']],
  ['research', 'Multi-source fact-checking',
    'Cross-check claims across sources to improve report reliability.',
    ['Gather multiple sources', 'Flag conflicts', 'Confidence scoring']],
  ['research', 'Research depth scaling',
    'Scale research depth (brief/standard/deep) with more sources and reasoning.',
    ['Depth controls source count', 'More steps for deep', 'Configurable limits']],
  ['research', 'Research report export',
    'Export research reports as markdown/PDF.',
    ['Export to markdown', 'Export to PDF', 'Clean formatting']],
  ['research', 'Research report caching',
    'Cache research reports to avoid recomputing identical queries.',
    ['Cache by topic+focus+depth', 'TTL', 'Bypass option']],
  ['research', 'Research follow-up context',
    'Keep follow-up research in context of the prior report.',
    ['Store recent reports', 'Inject as context', 'Follow-up handling']],
  ['research', 'Streaming research reports',
    'Stream research reports token-by-token instead of returning all at once.',
    ['Stream report generation', 'Live rendering', 'Cancel support']],
  ['research', 'Citation formatting',
    'Format citations consistently across reports.',
    ['Consistent citation style', 'Numbered references', 'In-text markers']],
  ['research', 'Research topic decomposition',
    'Break a broad research topic into sub-questions for thorough coverage.',
    ['Decompose topic', 'Research each sub-question', 'Synthesize results']],

  // ---- Files ----
  ['files', 'File upload endpoint',
    'Add an endpoint to upload files to the server\'s files directory.',
    ['POST /api/files upload', 'Validation', 'Store in FILES_DIR']],
  ['files', 'File versioning',
    'Keep versions of files so changes are auditable and revertible.',
    ['Version on overwrite', 'Retrieve by version', 'List versions']],
  ['files', 'Large file streaming',
    'Stream large files efficiently instead of loading fully into memory.',
    ['Stream file reads', 'Chunked responses', 'Memory bounded']],
  ['files', 'Extended file preview types',
    'Preview more file types (images, PDFs, markdown, data).',
    ['Type detection', 'Renderer per type', 'Safe previews']],
  ['files', 'File search',
    'Search files by name/content.',
    ['Name search', 'Content search', 'Fast index']],
  ['files', 'File organization into folders',
    'Support folders for organizing files.',
    ['Folder paths', 'List/create/delete', 'Nested listing']],
  ['files', 'File access permissions',
    'Gate file access behind permissions.',
    ['Permission per file/folder', 'Check on access', 'Deny clearly']],
  ['files', 'File size limits and chunking',
    'Enforce size limits and chunk large uploads/downloads.',
    ['Configurable max size', 'Chunked upload', 'Clear errors']],

  // ---- Security ----
  ['security', 'Prompt injection defense',
    'Defend against prompt injection in user input and tool outputs.',
    ['Detect injection patterns', 'Sanitize inputs/outputs', 'Isolate instructions from data']],
  ['security', 'SSRF protection for web tools',
    'Prevent web tools from reaching internal/private addresses.',
    ['Block private IP ranges', 'Validate redirects', 'Allowlist where possible']],
  ['security', 'Secrets management beyond env vars',
    'Move secrets out of env-only into a managed secrets store.',
    ['Secrets store integration', 'Inject at runtime', 'Rotate safely']],
  ['security', 'Input sanitization and validation',
    'Sanitize and validate all inputs at the API boundary.',
    ['Validate request bodies', 'Sanitize text', 'Reject malformed input']],
  ['security', 'Agent code sandboxing',
    'Run agent/tool code in an isolated sandbox to contain failures.',
    ['Execution isolation', 'Resource caps', 'No secret leakage']],
  ['security', 'Tool output sanitization',
    'Sanitize tool outputs before they enter the model context.',
    ['Strip dangerous content', 'Limit size', 'Label untrusted data']],
  ['security', 'API rate limiting',
    'Rate limit API endpoints to prevent abuse.',
    ['Limit per endpoint/user', 'Return 429', 'Configurable limits']],
  ['security', 'CORS tightening',
    'Tighten the currently permissive CORS to only trusted origins.',
    ['Allowlist origins', 'Configurable', 'Safe defaults']],
  ['security', 'Encryption at rest for sensitive data',
    'Encrypt sensitive data at rest (memory, DB).',
    ['Encrypt sensitive fields', 'Key management', 'Decrypt on use']],
  ['security', 'Dependency security audit',
    'Regularly audit dependencies for vulnerabilities.',
    ['Automated vuln scanning', 'Upgrade policy', 'Track CVEs']],
  ['security', 'Automated secret rotation',
    'Automate rotation of keys and tokens on a schedule.',
    ['Rotation schedule', 'Safe swap without downtime', 'Audit rotations']],
  ['security', 'Data loss prevention',
    'Prevent accidental exfiltration of sensitive data.',
    ['Detect sensitive patterns', 'Block/redact outbound', 'Policy-driven']],

  // ---- Performance ----
  ['performance', 'Connection pooling for DB and upstreams',
    'Pool DB and upstream HTTP connections for throughput.',
    ['Pool DB connections', 'Pool provider HTTP', 'Reuse and health-check']],
  ['performance', 'Response caching layer',
    'Add a caching layer for repeated read-heavy responses.',
    ['Cache read responses', 'TTL and invalidation', 'Skip for dynamic']],
  ['performance', 'Background job queue',
    'Move long tasks (research, agent runs) to a background queue.',
    ['Queue for long tasks', 'Worker processing', 'Progress tracking']],
  ['performance', 'Per-endpoint concurrency limits',
    'Limit concurrency per endpoint to protect the server.',
    ['Concurrency cap per route', 'Queue or reject', 'Configurable']],
  ['performance', 'SSE request coalescing',
    'Coalesce concurrent identical SSE requests to reduce upstream load.',
    ['Detect duplicate streams', 'Share one upstream', 'Stream to all clients']],
  ['performance', 'Static asset caching',
    'Cache static assets for the embedded UI and console.',
    ['Cache-Control headers', 'Long TTL with revalidation', 'Compression']],
  ['performance', 'Streaming buffer memory optimization',
    'Optimize memory used by streaming buffers.',
    ['Bound buffer sizes', 'Reuse buffers', 'No unbounded growth']],
  ['performance', 'Stateless horizontal scaling',
    'Make the server stateless so it can scale horizontally.',
    ['Externalize state', 'No in-process affinity', 'Scale behind a load balancer']],
  ['performance', 'Load testing',
    'Load test the server to find and fix bottlenecks.',
    ['Load test suite', 'Sustained load', 'Profile and optimize']],
  ['performance', 'Latency profiling',
    'Profile request latency end-to-end to find hot spots.',
    ['Per-stage timing', 'Profile endpoint', 'Surface in observability']],

  // ---- Testing ----
  ['testing', 'Unit test coverage for server modules',
    'Raise unit test coverage across server modules (brain, agent, tools, db).',
    ['Cover core modules', 'Target coverage threshold', 'Run in CI']],
  ['testing', 'Integration tests for API endpoints',
    'Add integration tests that exercise the API end to end.',
    ['Test each endpoint', 'Fixtures and state', 'Run in CI']],
  ['testing', 'End-to-end tests for the console',
    'Add E2E tests for the console flows (chat, build, usage).',
    ['E2E test suite', 'Key user flows', 'Run in CI']],
  ['testing', 'Fuzzing for tool parsers',
    'Fuzz tool argument parsers to catch crashes on bad input.',
    ['Fuzz targets', 'Run in CI', 'Fix discovered crashes']],
  ['testing', 'Property-based tests',
    'Add property-based tests for tools and agent logic.',
    ['Property tests', 'Randomized inputs', 'Shrink failures']],
  ['testing', 'CI test matrix',
    'Run tests across a matrix of platforms/versions.',
    ['Matrix builds', 'Cover Rust + Node', 'Report per cell']],
  ['testing', 'Mutation testing',
    'Use mutation testing to measure test quality.',
    ['Mutation run', 'Target modules', 'Improve tests where weak']],
  ['testing', 'Load and stress tests',
    'Automated load/stress tests for capacity planning.',
    ['Load test scenarios', 'Thresholds', 'Regression detection']],
  ['testing', 'UI snapshot tests',
    'Snapshot tests for console components to catch regressions.',
    ['Snapshot suite', 'Update workflow', 'Run in CI']],
  ['testing', 'Test data fixtures',
    'A shared fixtures/test-data library for consistent tests.',
    ['Fixture library', 'Reusable data', 'Documented usage']],

  // ---- Documentation ----
  ['docs', 'API reference documentation',
    'Auto-generate and publish an API reference for all endpoints.',
    ['OpenAPI spec', 'Rendered reference', 'Examples per endpoint']],
  ['docs', 'Architecture documentation',
    'Document the system architecture for contributors.',
    ['Architecture overview', 'Component diagrams', 'Data flow']],
  ['docs', 'Agent authoring guide',
    'A guide for authoring new agents (prompts, roles, registration).',
    ['Step-by-step guide', 'Templates', 'Common patterns']],
  ['docs', 'Tool authoring guide',
    'A guide for adding new tools to the registry.',
    ['Tool structure', 'Param schemas', 'Testing a tool']],
  ['docs', 'Deployment guide',
    'A complete guide for deploying Mosh (Render, Docker, local).',
    ['Deploy steps per target', 'Env vars reference', 'Troubleshooting']],
  ['docs', 'Contributing guide',
    'A contributing guide with setup and workflow.',
    ['Setup steps', 'Branch/commit workflow', 'Testing requirements']],
  ['docs', 'Examples and tutorials',
    'Examples and tutorials for common tasks.',
    ['Task examples', 'Walkthroughs', 'Copy-paste recipes']],
  ['docs', 'Troubleshooting guide',
    'A troubleshooting guide for common issues.',
    ['Symptom->fix entries', 'Common errors', 'Searchable']],
  ['docs', 'Changelog and versioning policy',
    'A changelog and a clear versioning policy.',
    ['Keep a changelog', 'Semantic versioning', 'Release process']],
  ['docs', 'Onboarding checklist',
    'A new-user onboarding checklist.',
    ['First-run checklist', 'Getting-started path', 'Next steps']],

  // ---- Infra ----
  ['infra', 'Docker hardening',
    'Harden the Dockerfile (non-root user, minimal image, healthcheck).',
    ['Non-root runtime', 'Minimal base image', 'Healthcheck configured']],
  ['infra', 'Multi-region deployment',
    'Support deploying to multiple regions for latency and redundancy.',
    ['Region config', 'Deploy to regions', 'Geo routing']],
  ['infra', 'Blue-green deployment strategy',
    'Adopt blue-green deploys for zero-downtime releases.',
    ['Two-environment strategy', 'Traffic switch', 'Rollback']],
  ['infra', 'Infrastructure as code',
    'Define infrastructure as code for reproducible environments.',
    ['IaC for infra', 'Versioned config', 'Reproducible deploys']],
  ['infra', 'Environment-specific configuration',
    'Clean separation of dev/staging/prod configuration.',
    ['Env profiles', 'Override mechanism', 'No secrets in code']],
  ['infra', 'Database migration automation',
    'Automate DB migrations in the deploy pipeline.',
    ['Auto-run migrations', 'Safe ordering', 'Rollback support']],
  ['infra', 'Backup automation',
    'Automate backups of persistent data on a schedule.',
    ['Scheduled backups', 'Retention policy', 'Verification']],
  ['infra', 'Rollback automation',
    'Automate rollback to a previous deploy on failure.',
    ['Health-gated rollback', 'One-command rollback', 'Restore data']],

  // ---- Analytics ----
  ['analytics', 'Usage analytics aggregation',
    'Aggregate usage events into analytics-ready storage.',
    ['Event collection', 'Aggregation pipeline', 'Queryable store']],
  ['analytics', 'Agent performance analytics',
    'Analytics on agent performance and success rates.',
    ['Per-agent metrics', 'Trends over time', 'Comparison views']],
  ['analytics', 'Cost analytics per user/tenant',
    'Break down costs per user and tenant.',
    ['Cost attribution', 'Per-tenant breakdown', 'Budget tracking']],
  ['analytics', 'Funnel and conversion analytics',
    'Track key flows (build, run, success) as funnels.',
    ['Funnel definitions', 'Step tracking', 'Drop-off analysis']],
  ['analytics', 'Analytics data export',
    'Export analytics data for external analysis.',
    ['Export endpoints', 'Common formats', 'Filtered export']],
  ['analytics', 'Real-time analytics dashboard',
    'A live dashboard of key metrics.',
    ['Live metric stream', 'Dashboard UI', 'Refresh cadence']],

  // ---- Developer Experience ----
  ['devx', 'Public SDK (JavaScript and Python)',
    'Publish an SDK for the Mosh API in JS and Python.',
    ['JS SDK', 'Python SDK', 'Typed and documented']],
  ['devx', 'CLI tool for Mosh',
    'A CLI to interact with a Mosh server (chat, agents, tools).',
    ['CLI commands', 'Config via flags/env', 'Good errors and help']],
  ['devx', 'Webhook events for agent runs',
    'Emit webhook events for agent/tool lifecycle so systems can integrate.',
    ['Event definitions', 'Webhook registration', 'Delivery and retries']],
  ['devx', 'API versioning (v1)',
    'Introduce a stable versioned API surface.',
    ['/api/v1 namespace', 'Deprecation policy', 'Backward compat']],
  ['devx', 'OpenAPI spec generation',
    'Generate an OpenAPI spec from the server for clients and docs.',
    ['Auto-generated spec', 'Published docs', 'Client generation']],
  ['devx', 'Developer sandbox/playground',
    'A playground to try agents/tools against a Mosh server.',
    ['Interactive playground', 'Save/share snippets', 'Quick docs']],
  ['devx', 'One-command local dev (docker compose)',
    'A single docker-compose command to run server + console locally.',
    ['compose file for full stack', 'One command up', 'Isolated envs']],
  ['devx', 'API changelog and deprecation notices',
    'A changelog and deprecation notices for API consumers.',
    ['API changelog', 'Deprecation timeline', 'Migration notes']],

  // ---- Compliance ----
  ['compliance', 'GDPR data handling',
    'Handle GDPR requirements (lawful basis, rights, erasure).',
    ['Data subject rights', 'Erasure on request', 'Processing records']],
  ['compliance', 'Data retention policies',
    'Define and enforce retention policies per data type.',
    ['Retention per data type', 'Auto-expire', 'Policy documentation']],
  ['compliance', 'Immutable audit log',
    'Make the audit log tamper-evident/immutable.',
    ['Append-only storage', 'Integrity checks', 'Retention-safe']],
  ['compliance', 'Access review workflow',
    'A workflow to periodically review access and permissions.',
    ['Review cadence', 'Reviewer tooling', 'Remediate access']],

  // ---- Community ----
  ['community', 'Issue triage workflow and templates',
    'Set up issue templates and a triage workflow for contributions.',
    ['Issue templates', 'Triage labels/process', 'Maintainer docs']],
  ['community', 'Roadmap tracking dashboard',
    'A dashboard to track the roadmap (this set of issues) by status.',
    ['Roadmap board view', 'Status categories', 'Progress metrics']],
  ['community', 'Public agent and tool plugin registry',
    'Allow community contributors to publish and share reusable Mosh agents and tools.',
    ['Package format for community plugins', 'Submission and review guidelines', 'Searchable community index']],
  ['community', 'Good-first-issue labeling and contributor onboarding automation',
    'Automatically greet first-time contributors and curate starter roadmap tasks.',
    ['Curated good-first-issue criteria', 'PR/issue welcome guidance', 'Contributor recognition changelog']],
]

function body(issue) {
  const [, , desc, acs] = issue
  const lines = [
    desc,
    '',
    '**Acceptance criteria**',
    ...acs.map((a) => `- ${a}`),
    '',
    `**Context:** part of the Mosh roadmap toward an enterprise-grade agent. Tracked under \`${issue[0]}\`.`,
  ]
  return lines.join('\n')
}

function getToken() {
  const envToken = process.env.ROADMAP_PAT || process.env.GITHUB_TOKEN || process.env.GH_TOKEN
  if (envToken && envToken.trim()) return envToken.trim()
  return execFileSync('gh', ['auth', 'token'], { encoding: 'utf8' }).trim()
}

const sleep = (ms) => new Promise((resolve) => setTimeout(resolve, ms))

async function verifyUserOwner(token) {
  const res = await fetch('https://api.github.com/user', {
    headers: {
      Authorization: `Bearer ${token}`,
      Accept: 'application/vnd.github+json',
      'X-GitHub-Api-Version': '2022-11-28',
      'User-Agent': 'mosh-roadmap-generator',
    },
  })
  if (!res.ok) {
    throw new Error(
      `Refusing to run with a bot/integration token (GET /user returned ${res.status}). ` +
        `Run with Nour-yahyaoui's personal token so issues are authored by Nour-yahyaoui.`
    )
  }
  const user = await res.json()
  if (user.type === 'Bot' || user.login?.endsWith('[bot]')) {
    throw new Error(`Refusing to create issues as bot "${user.login}". Expected user Nour-yahyaoui.`)
  }
  console.log(`Authenticated as GitHub user: ${user.login}`)
  return user.login
}

async function fetchExistingIssues(token) {
  const existingUserIssues = new Map()
  const botIssues = []
  let page = 1
  while (true) {
    const url = `https://api.github.com/repos/${REPO}/issues?state=all&per_page=100&page=${page}`
    const res = await fetch(url, {
      headers: {
        Authorization: `Bearer ${token}`,
        Accept: 'application/vnd.github+json',
        'X-GitHub-Api-Version': '2022-11-28',
        'User-Agent': 'mosh-roadmap-generator',
      },
    })
    if (!res.ok) {
      const txt = await res.text()
      throw new Error(`Failed to list existing issues (${res.status}): ${txt}`)
    }
    const data = await res.json()
    if (!Array.isArray(data) || data.length === 0) break
    for (const item of data) {
      if (item.pull_request) continue
      const isBot = item.user?.type === 'Bot' || item.user?.login === 'github-actions[bot]'
      if (isBot) {
        botIssues.push({ number: item.number, nodeId: item.node_id, state: item.state })
      } else if (item.title) {
        existingUserIssues.set(item.title, item.number)
      }
    }
    if (data.length < 100) break
    page++
  }
  return { existingUserIssues, botIssues }
}

async function purgeBotIssues(token, botIssues) {
  if (botIssues.length === 0) return
  console.log(`Purging ${botIssues.length} bot-authored issues before creating user-owned issues...`)
  let deleted = 0
  for (const item of botIssues) {
    const res = await fetch('https://api.github.com/graphql', {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${token}`,
        Accept: 'application/vnd.github+json',
        'Content-Type': 'application/json',
        'User-Agent': 'mosh-roadmap-generator',
      },
      body: JSON.stringify({
        query: 'mutation($id: ID!) { deleteIssue(input: { issueId: $id }) { clientMutationId } }',
        variables: { id: item.nodeId },
      }),
    })
    const json = await res.json().catch(() => ({}))
    if (res.ok && !json.errors) {
      deleted++
    }
  }
  console.log(`Deleted ${deleted}/${botIssues.length} bot-authored issues.`)
}

async function createIssueWithRetry(token, issue) {
  const [category, title] = issue
  const payload = JSON.stringify({
    title,
    body: body(issue),
    labels: ['roadmap', category],
  })

  for (let attempt = 1; attempt <= 6; attempt++) {
    const res = await fetch(`https://api.github.com/repos/${REPO}/issues`, {
      method: 'POST',
      headers: {
        Authorization: `Bearer ${token}`,
        Accept: 'application/vnd.github+json',
        'Content-Type': 'application/json',
        'X-GitHub-Api-Version': '2022-11-28',
        'User-Agent': 'mosh-roadmap-generator',
      },
      body: payload,
    })

    if (res.status === 201) {
      return await res.json()
    }

    const errText = await res.text()

    if (res.status === 403 && errText.includes('Resource not accessible by integration')) {
      const err = new Error(`403 Resource not accessible by integration (token lacks issues:write)`)
      err.fatal = true
      throw err
    }

    const isRateLimit =
      res.status === 429 ||
      (res.status === 403 &&
        (errText.toLowerCase().includes('rate limit') || errText.toLowerCase().includes('abuse')))
    const isServerErr = res.status >= 500

    if ((isRateLimit || isServerErr) && attempt < 6) {
      const retryAfterHeader = Number(res.headers.get('retry-after'))
      const waitSec = Number.isFinite(retryAfterHeader) && retryAfterHeader > 0
        ? retryAfterHeader + 2
        : isRateLimit
          ? 65
          : attempt * 5
      console.log(`  [retry ${attempt}/5] HTTP ${res.status} on "${title}" — waiting ${waitSec}s...`)
      await sleep(waitSec * 1000)
      continue
    }

    throw new Error(`HTTP ${res.status}: ${errText}`)
  }
}

async function main() {
  const token = getToken()
  await verifyUserOwner(token)
  const { existingUserIssues: existing, botIssues } = await fetchExistingIssues(token)
  await purgeBotIssues(token, botIssues)
  console.log(`Found ${existing.size} existing user-authored issues on ${REPO}. Target total: ${ISSUES.length}.`)

  let created = 0
  let skipped = 0
  let failed = 0
  const failures = []

  for (let i = 0; i < ISSUES.length; i++) {
    const issue = ISSUES[i]
    const [, title] = issue

    if (existing.has(title)) {
      console.log(`#${i + 1} skipped (already exists as #${existing.get(title)}): ${title}`)
      skipped++
      continue
    }

    try {
      const data = await createIssueWithRetry(token, issue)
      console.log(`#${i + 1} created issue #${data.number}: ${title}`)
      existing.set(title, data.number)
      created++
      if (i + 1 < ISSUES.length) {
        await sleep(1000)
      }
    } catch (e) {
      failed++
      failures.push(`#${i + 1} ${title}: ${e.message}`)
      console.error(`#${i + 1} FAILED: ${title} — ${e.message}`)
      if (e.fatal) {
        console.error('Aborting early due to fatal permission error.')
        break
      }
    }
  }

  console.log(
    `\n=== Done: ${created} created, ${skipped} skipped, ${failed} failed of ${ISSUES.length} ===`
  )
  if (failures.length) {
    console.log('Failures:')
    failures.forEach((f) => console.log(' - ' + f))
    process.exit(1)
  }
}

main().catch((err) => {
  console.error(err)
  process.exit(1)
})

