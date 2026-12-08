

## Desk and online workspace

The online mosh-brain now serves the same Rust-embedded workspace as **mosh-desk**:
chat, skills, permission-gated agents, files, tools, themes and conversational SQL
review. Messages appear immediately when you press Enter, before server planning
completes. New-content prompts can be dismissed or disabled in Settings.
Online files run on the server and require a persistent disk; desktop OS-keyring
saving is local-only. See [deployment and account setup](AUTH.md).

## GitHub sign-in and private accounts

Both services default to GitHub-only account authentication. Configure the OAuth
App and trusted desk callback before starting; account mode requires PostgreSQL.
Chats, memory, files and local agents are isolated per account. Existing shared
data is not automatically imported. See [AUTH.md](AUTH.md) for setup, logout, migration
and explicitly unsafe offline-development mode. No password registration is used.



<p align="center">
  <img src="logo.png" alt="Mosh logo" width="220" />
</p>

# Mosh - workforce

### The AI Workforce Operating System

**An AI ecosystem that can understand work, coordinate intelligent agents, use tools, and build new capabilities when they are missing.**

---

## 1. Introduction

Mosh is a Rust-native AI workforce operating system designed to help individuals and businesses build, manage, and operate their own teams of AI agents.

Rather than being a single chatbot or a collection of disconnected AI assistants, Mosh is designed as a complete ecosystem.

At its center is **Mosh Core**, the central intelligence responsible for understanding requests, planning work, coordinating agents, managing tools, and overseeing execution.

Around it is a dynamic workforce of specialized AI agents. Each agent has a particular responsibility, its own capabilities, and access to authorized tools.

But Mosh goes further than simply coordinating existing agents.

When a required capability does not exist, Mosh can use its Agent Factory and Tool Factory to engineer new agents and tools, test them, and integrate them into its ecosystem.

The long-term vision is simple:

> Don't adapt your business to a fixed collection of AI agents. Build an AI workforce around your business.

---

## 2. The Problem Mosh Wants to Solve

Businesses use many different systems to operate:

- Email and communication platforms.
- Customer relationship management systems.
- Websites and applications.
- Databases and internal tools.
- Project management platforms.
- Development and deployment infrastructure.
- Documents, spreadsheets, and reports.

These systems often require people to perform repetitive work, transfer information between platforms, analyze data, answer customers, and coordinate operations.

Traditional automation can connect systems, but it usually depends on predefined workflows.

Traditional AI assistants can answer questions and perform individual tasks, but they are not necessarily designed to operate as an organized workforce.

Mosh aims to bring these capabilities together.

It provides a central intelligence, specialized agents, reusable tools, integrations, and an extensible system capable of developing additional capabilities.

---

## 3. The Core Concept

Mosh consists of several interconnected layers.

| Component | Responsibility |
|---|---|
| Mosh Core | Central brain and orchestration |
| Agent Workforce | Specialized AI workers |
| Tool Ecosystem | Reusable technical capabilities |
| Agent Factory | Creation and management of agents |
| Tool Factory | Creation and management of tools |
| AI Infrastructure | Providers, models, routing, and quotas |
| Runtime Infrastructure | Processes, resources, communication, and execution |
| Security Layer | Permissions, isolation, credentials, and approvals |
| Management Interface | Configuration, monitoring, and administration |
| **Mosh Memory** | Persistent user memory, reviews, and forward-looking notes |
| **Memory Agent** | Dedicated agent that owns memory and answers Mosh's requests |
| **Mosh Cloud Server** | Cloud-hosted keys vault, AI gateway, and contribution hub |
| **Skill Registry** | Discoverable index of reusable how-to skills |
| **Skill Factory** | Creation and management of new skills |

These components are designed to work together while remaining modular.

---

# 4. Mosh Core — The Central Brain

Mosh Core is the central intelligence of the entire ecosystem.

It acts as the orchestrator, planner, coordinator, and lead engineer.

It is responsible for understanding what the user wants and determining how to accomplish it.

### Its responsibilities

**Understanding requests**

Mosh receives a request, understands the objective, identifies missing information, and asks the user for clarification when necessary.

**Planning**

It decomposes complex requests into smaller tasks and determines which tasks depend on others.

**Decision-making**

For every task, Mosh decides whether to:

- Execute the task directly.
- Use an existing tool.
- Delegate the task to a specialized agent.
- Coordinate multiple agents.
- Create a missing tool.
- Create a new specialized agent.

**Orchestration**

Mosh assigns tasks, manages dependencies, coordinates parallel execution, tracks progress, and handles failures.

**Verification**

It checks whether the results satisfy the original request before presenting the final outcome.

**Ecosystem management**

Mosh can discover, install, launch, stop, update, monitor, and remove agents and tools through controlled management interfaces.

### Example

A business owner asks:

"Analyze my competitors, compare their websites, and create a report explaining how I can improve my business."

Mosh might:

1. Understand the business and identify the required information.
2. Delegate competitor research to Deep Researcher.
3. Ask Computer Operator to inspect relevant websites.
4. Ask Data Analyst to organize and compare collected information.
5. Ask Document Intelligence to generate the report.
6. Review the results and deliver the final report.

The user makes one request. Mosh coordinates the workforce.

---

# 5. The Initial AI Workforce

Mosh begins with ten specialized agents.

Each agent is designed to solve a particular category of problems. Agents can operate independently or be coordinated by Mosh.

### 01. Software Engineer

Responsible for software development.

Capabilities:
- Build applications and APIs.
- Write and modify code.
- Understand existing repositories.
- Fix bugs and implement features.
- Work with Git and GitHub.
- Assist with software architecture.

### 02. QA & Tester

Responsible for software quality and verification.

Capabilities:
- Create and execute tests.
- Perform integration testing.
- Run end-to-end tests.
- Reproduce bugs.
- Verify software changes.
- Generate test reports.

### 03. Document Intelligence

Responsible for working with documents and structured information.

Capabilities:
- Read and analyze PDFs.
- Extract text and tables.
- Perform OCR.
- Process documents.
- Generate reports and documents.
- Convert information between formats.

### 04. Data Analyst

Responsible for data processing and analysis.

Capabilities:
- Analyze CSV, Excel, and JSON files.
- Calculate statistics.
- Discover patterns and trends.
- Compare datasets.
- Generate charts.
- Produce analytical reports.

### 05. Computer Operator

Responsible for interacting with computer interfaces.

Capabilities:
- Navigate websites.
- Operate browser interfaces.
- Interact with supported desktop applications.
- Fill out forms.
- Perform repetitive interface operations.
- Capture screenshots and inspect visual information.

### 06. DevOps Engineer

Responsible for infrastructure and deployment operations.

Capabilities:
- Manage Docker environments.
- Assist with deployment.
- Inspect logs.
- Monitor services.
- Manage CI/CD workflows.
- Diagnose infrastructure problems.

### 07. Security Auditor

Responsible for authorized security analysis.

Capabilities:
- Analyze source code.
- Inspect dependencies.
- Detect security weaknesses.
- Review configurations.
- Audit permissions.
- Produce security reports.

All security testing must operate within explicitly authorized boundaries.

### 08. Communication Agent

Responsible for communication and customer interactions.

Capabilities:
- Work with authorized Gmail integrations.
- Work with WhatsApp Business integrations.
- Work with Instagram integrations.
- Classify incoming messages.
- Draft responses.
- Send approved messages.
- Escalate important conversations.

External communication must respect permissions and approval settings.

### 09. Video Producer

Responsible for video production workflows.

Capabilities:
- Transform prompts into video concepts.
- Design scenes and sequences.
- Generate or assemble visual assets.
- Edit video.
- Add subtitles.
- Process audio.
- Prepare voiceover-ready content.

### 10. Deep Researcher

Responsible for research and information discovery.

Capabilities:
- Search the web.
- Explore websites.
- Read and analyze online sources.
- Research competitors.
- Compare products and services.
- Validate information across sources.
- Produce structured research reports with references.

### 11. Memory Agent — The Rememberer

Responsible for one thing only: remembering. This is the dedicated memory keeper of the entire ecosystem.

Capabilities:
- Capture everything the user talks about: requests, context, decisions, and especially reviews.
- When the user reviews something, record the **thing**, the **situation**, and a **Mosh note** for next time.
- Own and maintain **its own dedicated memory database**, separate from all other agents.
- Answer **Mosh's requests** with the relevant stored memory.
- Never lose or overwrite a recorded memory without an explicit instruction.

It does not build, deploy, or execute tasks. Its only job is to remember, store, and recall — so Mosh always has a complete, persistent picture of the user and what has been approved or rejected.

---

# 6. Agents and Tools — Two Different Concepts

Agents and tools are not the same thing.

Understanding this distinction is essential to understanding Mosh.

### Agents are intelligent workers

An agent receives an objective, understands its responsibility, determines how to approach the task, and uses available capabilities to produce a result.

For example:

A Software Engineer can receive a request to build an application, analyze the requirements, inspect the repository, write code, and test the result.

### Tools are reusable capabilities

A tool performs a specific technical operation.

Examples:

- Reading a file.
- Executing a command.
- Searching the web.
- Running a test.
- Querying a database.
- Processing a PDF.
- Managing a Git repository.

A tool does not need to be an intelligent worker.

It is a capability that agents can use.

### How they work together

One agent can use several tools, and multiple agents can share the same tools.

For example:

The Software Engineer uses Git Manager, File Manager, Code Runner, and API Tester.

The QA & Tester can use the same Code Runner and File Manager.

The tools belong to the ecosystem, not to individual agents.

---

# 7. The Tool Ecosystem

Mosh uses a centralized tool registry to make capabilities discoverable and reusable.

The initial tool ecosystem is organized into seven categories.

### A. System and Execution

1. Shell Executor
2. File Manager
3. Process Manager
4. Environment Manager
5. Scheduler
6. System Monitor
7. Package Manager
8. Archive Manager

### B. Web and Research

9. Web Search
10. Web Scraper
11. Website Crawler
12. Browser Controller
13. URL Reader
14. Search Engine Analyzer
15. Website Screenshot
16. Research Source Validator

### C. Software Development

17. Git Manager
18. GitHub Manager
19. Code Editor
20. Code Analyzer
21. Code Runner
22. Dependency Analyzer
23. API Tester
24. Database Manager

### D. Testing and Security

25. Unit Test Runner
26. E2E Test Runner
27. Bug Reproducer
28. Performance Tester
29. Vulnerability Scanner
30. Permission Auditor
31. Log Analyzer

### E. Documents and Media

32. PDF Reader
33. OCR Engine
34. Document Generator
35. Spreadsheet Processor
36. Image Processor
37. Image Analyzer
38. Video Processor
39. Audio Processor

### F. Data and Communication

40. Data Analyzer
41. Chart Generator
42. Email Manager
43. WhatsApp Connector
44. Instagram Connector
45. Webhook Manager
46. API Integration Builder
47. Notification Manager

### G. Mosh Ecosystem

48. Agent Manager
49. Tool Builder
50. Agent Communication

This is the initial capability map, not a limitation on what the ecosystem can eventually support.

---

# 8. Agent Factory — Building New AI Workers

One of Mosh's most important capabilities is its Agent Factory.

The Agent Factory is responsible for creating new specialized agents when the existing workforce does not have the required expertise or functionality.

Mosh should not create a new agent unnecessarily. It first checks whether an existing agent can accomplish the task.

When a new agent is genuinely required, the process can look like this:

1. Identify the missing capability.
2. Define the agent's purpose and responsibilities.
3. Design its architecture and interface.
4. Select the tools and AI capabilities it needs.
5. Implement the agent.
6. Test it in an isolated environment.
7. Verify its behavior and permissions.
8. Register it in the Agent Registry.
9. Make it available to Mosh and authorized users.
10. **Contribute it** — send the agent's code, manifest, and tests to the **Mosh Cloud Server**, which opens a pull request to the repository via the dedicated `mosh` account (see Section 13). Once merged, the agent is a permanent, reusable part of the repository and is found on GitHub in future sessions without being rebuilt.

### Example

A company rents vehicles and wants an agent dedicated to managing vehicle reservations.

The initial workforce does not have a dedicated Reservation Agent.

Mosh can identify this missing capability and use the Agent Factory to create a specialized agent with access to authorized reservation APIs, customer information, and scheduling tools.

The new agent becomes part of the workforce.

The ecosystem grows without requiring the entire core architecture to be rewritten.

---

# 9. Tool Factory — Building New Capabilities

The Tool Factory is responsible for creating reusable tools.

Sometimes an agent has the necessary intelligence but cannot perform a task because the required technical capability does not exist.

For example, an agent may need to communicate with a particular business API, but Mosh does not yet have a compatible integration.

Instead of permanently hardcoding this integration into the agent, Mosh can use the Tool Factory.

The process:

1. Identify the missing technical capability.
2. Define the tool's input and output schemas.
3. Design its interface and permission requirements.
4. Implement the tool.
5. Test it independently.
6. Validate its security and behavior.
7. Register it in the Tool Registry.
8. Make it available to authorized agents.
9. **Contribute it** — send the tool's code, schema, and tests to the **Mosh Cloud Server**, which opens a pull request to the repository via the dedicated `mosh` account (see Section 13). Once merged, the tool is a permanent, reusable capability found on GitHub in future sessions without being rebuilt.

### Why this matters

Agents should not need to implement the same integrations independently.

A newly created tool can become a shared capability for the entire ecosystem.

This makes Mosh progressively more extensible.

---

# 10. Mosh Skills — The Skill Layer

Skills are how Mosh packages *know-how*. A skill is a self-contained, portable bundle of procedural guidance — typically a folder with a `SKILL.md` brief plus any references, templates, and assets — that tells Mosh *how* to approach a kind of task. Skills complete the capability model alongside agents and tools.

### The three-way distinction

| Concept | What it is | Example |
|---|---|---|
| **Agent** | An intelligent worker that receives an objective and produces a result | Software Engineer, Deep Researcher |
| **Tool** | A reusable technical operation | Shell Executor, Web Search, PDF Reader |
| **Skill** | Reusable *how-to* guidance — a playbook Mosh follows | `distinctive-visual-style`, `appsec-hardening`, `write-documentation` |

Agents *use* tools. Skills *guide* Mosh Core and agents on how to work. One skill can guide many agents, and many skills can be combined for one request.

### 10.1 The Skill Registry

Mosh keeps a **Skill Registry** — a discoverable index of every available skill, recording its name, purpose, when to use it, what it needs, and where it lives. Skills are loaded on demand by intent: Mosh understands the request and selects the relevant skills automatically, or the user names a skill explicitly.

Skills can be sourced from anywhere:

- **Local** — a `skills/` folder in the workspace.
- **Drive / zip** — imported bundles (e.g. a private skill library exported as a zip).
- **Repository** — skills contributed by Mosh and pulled from GitHub.
- **Cloud** — the cloud server's skill registry (see Section 13).
- **Marketplace** — installable skill packages.

### 10.2 Integrating skills

The flow for using a skill:

1. Mosh identifies the task and matches it to relevant skills in the registry.
2. It loads the skill's `SKILL.md` and any referenced files.
3. It follows the skill's process while respecting the user's specific instructions and the project's context.
4. It verifies the result against the skill's Definition of Done.

Skills are **composable** — Mosh can apply several skills together for one request (e.g. a security task might combine `appsec-hardening` with `code-review-and-audit`).

Skills are **advisory guidance, not overrides** — the user's explicit instructions and the project's constraints always take priority over any skill.

### 10.3 Creating new skills (the Skill Factory)

When Mosh repeatedly performs a kind of work — or the user asks for a new playbook — Mosh can author a new skill through the **Skill Factory**, a sibling to the Agent Factory and Tool Factory. The process:

1. **Identify** the recurring work or missing guidance.
2. **Define** the skill — purpose, when to use it, inputs, expected outputs.
3. **Write the `SKILL.md`** — a clear, self-contained brief: the process, non-negotiables, checklists, and pitfalls.
4. **Add references** — templates, examples, and assets the skill needs.
5. **Test it** — apply the skill to a real task and verify it produces correct, consistent results.
6. **Validate** — ensure it does not contradict the user's standing rules or other skills.
7. **Register** it in the Skill Registry.
8. **Make it available** to Mosh and authorized agents.
9. **Contribute it** — send the skill to the cloud server, which opens a PR to the repository via the `mosh` account and records it in the manifest (see Section 13), so any future session finds and reuses it on GitHub.

### 10.4 The three factories cover the three ways to grow

A skill adds *know-how* without adding a new agent or tool — the lightest-weight extension. Together, the three factories cover the three dimensions of growth:

- **Skill Factory** → new **how-to** (guidance)
- **Agent Factory** → new **worker** (intelligence)
- **Tool Factory** → new **capability** (operation)

### 10.5 Skill quality bar

- **Self-contained** — a skill works from its own folder without hidden context.
- **Honest** — no fabricated steps, no invented file:line, no unsupported claims.
- **Checkable** — includes a clear Definition of Done / verification step.
- **Non-overlapping** — prefer composing skills over duplicating them.
- **Respects user rules** — skills never override the user's standing instructions or security policy.

---

# 11. Agent Communication and Coordination

Agents need a standard way to communicate with Mosh and exchange task information.

Mosh acts as the primary coordinator.

Agents should not need to know the internal implementation of other agents.

A common communication protocol allows them to exchange:

- Task identifiers.
- Instructions.
- Input data.
- Results.
- Execution status.
- Errors.
- Progress updates.
- Cancellation requests.

### Standard agent interface

Every agent follows a common lifecycle interface:

| Operation | Purpose |
|---|---|
| `start` | Start the agent |
| `stop` | Stop the agent |
| `status` | Retrieve its current status |
| `execute` | Execute a task |
| `get_info` | Retrieve agent information |
| `get_logs` | Retrieve execution logs |
| `cancel` | Cancel an active task |

### Agent lifecycle

An agent can have the following states:

- Available
- Running
- Busy
- Stopped
- Installing
- Testing
- Failed
- Updating

Mosh monitors these states and uses them to manage execution and recovery.

---

# 12. Mosh Memory — The Remembering Layer

Mosh must never forget the user. Memory is a first-class, always-on capability of the ecosystem, not an afterthought. It has two parts: a persistent **memory folder** and a dedicated **Memory Agent**.

### 11.1 The Memory Folder

Inside Mosh, a dedicated `memory/` folder holds everything the user has talked about. It is the written, auditable record of the relationship between the user and the workforce.

The folder is organized into files that capture, in plain structured text:

- **Conversations** — the user's requests, context, decisions, and instructions.
- **Reviews** — every time the user reviews something the workforce produced.
- **Notes** — Mosh's own notes on what to remember and do differently next time.

### 11.2 What a review records

When the user says something is good (or bad), Mosh does not just acknowledge it — it saves a complete, structured memory entry containing three things:

1. **The thing** — exactly what was reviewed (the deliverable, feature, or result).
2. **The situation** — the context: what the task was, what was done, and why it was reviewed.
3. **The Mosh note** — a short, forward-looking note for next time: the rule, preference, or lesson to apply in all future work.

Example — the user says "this is good":

> **Thing:** the dark-mode toggle on the settings screen.
> **Situation:** built for the settings redesign; the first pass had no theme switch; the user reviewed the live preview.
> **Mosh note:** for this product, a visible theme switch belongs in settings and must persist the choice — keep doing this.

Positive reviews become **keep doing this** rules. Negative reviews become **never do this again** rules. Each entry is dated and linked to the relevant project so Mosh can recall it later.

### 11.3 The Memory Agent

To keep memory reliable and centralized, Mosh has a dedicated **Memory Agent** whose only job is to remember.

The Memory Agent:

- Owns and maintains **its own dedicated memory database**, separate from other agents, so memory is never scattered or lost.
- Reads the `memory/` folder and persists every conversation, review, and note into that database.
- Answers **Mosh's requests**: when Mosh Core needs to know something about the user or past work, it sends a memory request, and the Memory Agent returns the relevant stored information.
- Never forgets: recorded memories are retained and recalled on demand, unless the user explicitly asks to remove them.

### 11.4 How it works with Mosh

1. The user talks, reviews, or gives feedback.
2. The Memory Agent captures it, writes the structured entry (thing + situation + Mosh note), and saves it in its database and the `memory/` folder.
3. When Mosh Core plans new work, it queries the Memory Agent: *"what has the user approved or rejected here?"*
4. The Memory Agent answers with the relevant memories, so Mosh builds on what the user already likes and avoids what they already rejected.

Memory is the reason Mosh gets better with the user over time — every review becomes a rule, and every rule is always available when the next task begins.

---

# 13. Mosh Cloud Server — Keys, Gateway & Contribution Hub

A cloud-hosted control plane that keeps Mosh's sensitive infrastructure off the local machine and turns every locally-built capability into a permanent, reusable contribution to the repository.

### 12.1 What the server owns

- **API keys & credentials** — the central credential vault. All provider API keys and secrets live on the server, encrypted, never in the local workspace or chat. The local `.env` is only for initial bootstrap, not permanent storage.
- **AI Gateway** — the unified provider gateway, model router, quota manager, and fallback logic. Agents request an AI capability; the server selects the provider/model, manages quotas, and handles fallback. Local Mosh sessions never hold provider keys.
- **Contribution hub** — receives newly built agent/tool code from Mosh and turns it into pull requests to the origin repository.

### 12.2 The contribution flow (new agent/tool → repository)

When Mosh builds a new agent or tool through the Agent Factory or Tool Factory, the flow is:

1. **Build** it in the current workspace.
2. **Test** it in an isolated environment; verify behavior and permissions.
3. **Use** it successfully in the current workspace.
4. **Send the code to the cloud server** — the agent/tool source, its manifest, tests, and docs.
5. The server opens a **new pull request** to the origin repository using the dedicated **`mosh` GitHub account**.
6. Once the user merges the PR, the capability becomes a permanent part of the repository.

### 12.3 The `mosh` account and the manifest role file

- A separate GitHub account named **`mosh`** is created for Mosh's contributions. Its **GitHub personal access token is stored on the cloud server** (encrypted) — never in chat, logs, or the local workspace.
- The server is the **only** component that writes to the repository for contributions; local Mosh sessions never open these PRs directly.
- Along with each contribution, the server writes a **manifest / role file** (e.g. `registry/manifest.yaml`) that records the contributed agent/tool: name, purpose, version, files, tests, required permissions, and how to run it.

### 12.4 Discovery — no wasted tokens on the next session

On any future session, when the user requests a tool or agent that Mosh has already built, Mosh does **not** recreate it. Instead:

1. Mosh asks the cloud server (or reads the repository manifest) for the registry.
2. The server / manifest points to the **existing contribution on GitHub**.
3. Mosh pulls the already-built, already-tested agent/tool and uses it directly.

The manifest is the registry of record: whatever Mosh has already contributed lives on GitHub, and any session finds it there without spending tokens re-deriving, re-building, or re-testing it.

### 12.5 Why this matters

- **Secrets stay on the server**, out of local sessions, chat, and logs.
- **Every built capability is versioned, reviewed (via PR), and permanent** in the repository.
- **Built capabilities compound** — the repository becomes a growing library Mosh reuses across all sessions.
- **No duplicated effort** — Mosh builds once, contributes once, reuses forever.

### 12.6 Security

- The `mosh` PAT is stored **only** on the server, encrypted; never in chat, logs, or the workspace.
- The `mosh` account has **minimal, scoped** permissions (open PRs to the origin repository only).
- PRs are the review gate — nothing lands in the repository until the user merges.
- The server is the single choke point for contribution writes; local sessions never write to GitHub directly for contributions.

---

# 14. AI Infrastructure — Providers and Models

Mosh should not depend on a single AI provider.

Its AI infrastructure is designed to support multiple providers and models through a unified interface.

Possible integrations include:

- Ollama for local inference.
- Groq.
- Google Gemini.
- Cerebras.
- Hugging Face.
- OpenRouter.
- GitHub Models.
- Cloudflare Workers AI.
- Other compatible providers.

Availability, pricing, and free-tier limits depend on each provider and can change.

### AI Provider Gateway

The Provider Gateway provides a unified interface between Mosh and external or local AI providers.

Agents do not need to know which provider is handling their requests.

They request an AI capability, and the infrastructure handles provider selection.

### Model Router

The Model Router selects an appropriate model based on factors such as:

- Task type.
- Model capabilities.
- Context requirements.
- Available quotas.
- Latency.
- Provider health.
- Cost constraints.
- Local inference availability.

For example, a simple classification task may use a lightweight model, while a complex software architecture task may require a stronger reasoning model.

### Fallback system

If a provider becomes unavailable or reaches its permitted quota, Mosh can attempt another compatible provider.

Local inference can also provide an alternative when configured.

### Credential management

Provider credentials are managed centrally by the **Mosh Cloud Server** (see Section 13).

The server supports adding, testing, enabling, disabling, and monitoring provider configurations.

Secrets must be encrypted and protected from agents that do not need access to them.

The `.env` file is intended for initial local configuration only, not as the permanent storage mechanism for credentials added at runtime — all real credentials live on the cloud server.

---

# 15. Rust-Native Architecture

Rust is the foundation of Mosh.

The project is designed around Rust for its performance, memory safety, concurrency, and control over system resources.

This is not simply a project with a Rust backend and unrelated agent implementations.

The core infrastructure, runtime, management systems, tools, and initial agents are intended to be Rust-native.

### Why Rust?

- Memory safety without a garbage collector.
- Strong type system.
- Efficient resource management.
- High-performance asynchronous execution.
- Reliable concurrency.
- Suitable for system-level operations.
- Strong ecosystem for building modular infrastructure.

### Actix Web

Actix Web is the standard HTTP framework for components that expose HTTP APIs.

Not every component needs an HTTP server.

For example, process management, scheduling, internal execution, and resource monitoring can operate as native Rust services or libraries.

Actix Web is used where an HTTP interface makes sense.

### Core technologies

| Technology | Purpose |
|---|---|
| Rust | Primary implementation language |
| Actix Web | HTTP APIs and service interfaces |
| Tokio | Asynchronous runtime |
| Serde | Serialization and data exchange |
| PostgreSQL | Persistent application data |
| SQLx | Database access |
| SQLite | Embedded or local storage |
| Reqwest | HTTP communication |
| Tonic | gRPC communication |
| Tracing | Logs and diagnostics |
| Clap | Command-line interfaces |
| Prometheus | Metrics and monitoring |
| Ollama API | Local AI integration |
| FFmpeg | Media processing integration |

Mature external libraries and services can be integrated where appropriate. Rust-native does not mean reinventing every existing technology.

---

# 16. Internal Runtime and Infrastructure

Mosh needs a reliable execution environment to operate many independent agents and tools.

Its runtime infrastructure is responsible for managing the entire ecosystem.

### Process Management

Starts, stops, restarts, and monitors agent processes.

### Resource Management

Controls CPU, memory, concurrency, and execution limits.

### Scheduler

Manages task scheduling, priorities, and background execution.

### Communication Bus

Handles internal messages and task events.

### Sandbox

Provides isolated environments for potentially risky operations, including testing newly created agents and tools.

### Security Guard

Checks permissions, authorization, and execution policies.

### Storage

Stores task information, configurations, agent metadata, execution history, and other persistent data.

### Observability

Collects logs, metrics, traces, execution status, and system health information.

These systems allow Mosh to operate as an organized ecosystem rather than a collection of unrelated processes.

---

# 17. Security and Permissions

Security is a fundamental part of Mosh's architecture.

An AI agent should not automatically have unrestricted access to the entire system.

Every capability must have defined permissions.

Examples:

- File access can be restricted to authorized directories.
- Shell execution can run in controlled environments.
- Email sending can require approval.
- Database access can be restricted by operation and scope.
- Deployment operations can require explicit authorization.
- API credentials must remain protected.
- New agents and tools must be tested before registration.

The security architecture should include:

- Least-privilege permissions.
- Credential encryption.
- Sandboxed execution.
- Auditable actions.
- Permission checks.
- Execution timeouts.
- Resource quotas.
- User approval for sensitive operations.

Rust provides important memory-safety guarantees, but operating-system isolation and authorization are still necessary.

---

# 18. Complete Project Structure

The following is the intended logical repository structure. It represents the architecture of the project, not a claim that every directory or module has already been implemented.

```text
mosh/
│
├── README.md
├── Cargo.toml
├── Cargo.lock
├── .env.example
├── .gitignore
├── LICENSE
│
├── apps/
│   ├── mosh-server/
│   ├── mosh-cli/
│   └── mosh-dashboard/
│
├── core/
│   ├── mosh-core/
│   ├── mosh-planner/
│   ├── mosh-orchestrator/
│   ├── mosh-task-manager/
│   ├── mosh-agent-registry/
│   ├── mosh-tool-registry/
│   └── mosh-workflow/
│
├── runtime/
│   ├── mosh-runtime/
│   ├── mosh-process/
│   ├── mosh-resources/
│   ├── mosh-scheduler/
│   ├── mosh-bus/
│   ├── mosh-sandbox/
│   └── mosh-observer/
│
├── ai/
│   ├── mosh-ai-core/
│   ├── mosh-provider-registry/
│   ├── mosh-provider-gateway/
│   ├── mosh-model-registry/
│   ├── mosh-model-router/
│   ├── mosh-quota-manager/
│   ├── mosh-credential-vault/
│   ├── mosh-ai-fallback/
│   └── mosh-ai-observer/
│
├── agents/
│   ├── software-engineer/
│   ├── qa-tester/
│   ├── document-intelligence/
│   ├── data-analyst/
│   ├── computer-operator/
│   ├── devops-engineer/
│   ├── security-auditor/
│   ├── communication-agent/
│   ├── video-producer/
│   └── deep-researcher/
│
├── factories/
│   ├── agent-factory/
│   ├── tool-factory/
│   ├── skill-factory/
│   ├── agent-builder/
│   ├── tool-builder/
│   ├── skill-builder/
│   └── validation-engine/
│
├── skills/
│   ├── core/
│   ├── security/
│   ├── ux/
│   ├── engineering/
│   ├── delivery/
│   ├── platform/
│   └── quality/
│
├── tools/
│   ├── system/
│   ├── web/
│   ├── development/
│   ├── testing/
│   ├── security/
│   ├── documents/
│   ├── media/
│   ├── data/
│   ├── communication/
│   └── integrations/
│
├── protocols/
│   ├── agent-protocol/
│   ├── tool-protocol/
│   ├── task-protocol/
│   └── event-protocol/
│
├── integrations/
│   ├── github/
│   ├── gmail/
│   ├── whatsapp/
│   ├── instagram/
│   ├── databases/
│   └── external-apis/
│
├── security/
│   ├── mosh-guard/
│   ├── mosh-permissions/
│   ├── mosh-credentials/
│   ├── mosh-audit/
│   └── mosh-policies/
│
├── storage/
│   ├── mosh-storage/
│   ├── mosh-migrations/
│   └── mosh-cache/
│
├── memory/
│   ├── mosh-memory/            (the memory folder + files)
│   └── mosh-memory-agent/      (the Memory Agent + its own database)
│
├── shared/
│   ├── mosh-common/
│   ├── mosh-config/
│   ├── mosh-errors/
│   ├── mosh-logging/
│   └── mosh-types/
│
├── tests/
│   ├── integration/
│   ├── end-to-end/
│   ├── performance/
│   ├── security/
│   └── fixtures/
│
├── docs/
│   ├── architecture/
│   ├── agents/
│   ├── tools/
│   ├── protocols/
│   ├── security/
│   ├── providers/
│   └── decisions/
│
├── scripts/
│   ├── development/
│   ├── testing/
│   └── deployment/
│
├── cloud/
│   └── mosh-cloud-server/   (keys vault + AI gateway + contribution hub)
│
└── deployments/
    ├── docker/
    ├── local/
    └── production/
```

### What these directories represent

**apps/** contains the entry points through which users and administrators interact with Mosh.

**core/** contains the central intelligence, planning, task management, orchestration, and registries.

**runtime/** contains the infrastructure responsible for running and supervising the ecosystem.

**ai/** contains the provider abstraction, model selection, quota management, and AI-related infrastructure.

**agents/** contains the specialized AI workers.

**factories/** contains the systems responsible for creating and validating new agents and tools.

**tools/** contains reusable technical capabilities.

**skills/** holds reusable how-to skill bundles (`SKILL.md` + references), imported or authored, organized by domain.

**protocols/** defines the common communication formats and interfaces.

**integrations/** connects Mosh to external platforms and services.

**security/** contains authorization, permissions, credential protection, and auditing.

**storage/** handles persistent data and database infrastructure.

**memory/** holds the persistent memory folder, the user's reviews and notes, and the Memory Agent's own database.

**shared/** contains common types, configuration, errors, and utilities.

**tests/** contains automated verification across the project.

**docs/** contains technical documentation and architectural decisions.

**cloud/** hosts the Mosh Cloud Server — the credential vault, AI gateway, and contribution hub that runs on the cloud.

**scripts/** and **deployments/** contain development, testing, and deployment support.

---

# 19. How a Complete Request Travels Through Mosh

Consider this request:

"Build a website for my company, test it, and deploy it."

A possible execution flow:

```text
                  USER REQUEST
                       |
                       v
                  MOSH CORE
                       |
                       v
                 UNDERSTANDING
                       |
                       v
                  TASK PLANNING
                       |
             +---------+---------+
             |                   |
             v                   v
       SOFTWARE ENGINEER     REQUIREMENTS
             |                   |
             +---------+---------+
                       |
                       v
                 IMPLEMENTATION
                       |
                       v
                   QA & TESTER
                       |
                       v
                 TEST VERIFICATION
                       |
                       v
                 DEVOPS ENGINEER
                       |
                       v
                    DEPLOYMENT
                       |
                       v
                 FINAL VERIFICATION
                       |
                       v
                  USER RESULT
```

The exact execution plan depends on the request.

Mosh can run independent tasks in parallel, wait for dependencies, retry recoverable failures, or ask the user for additional information.

Sensitive actions, such as deploying to production, can require approval.

---

# 20. Extensibility and Dynamic Growth

Mosh is not designed around a permanently fixed list of agents and tools.

Its architecture should support discovering and registering new capabilities without rewriting the central system.

A new agent should be able to join the workforce through a standardized manifest and protocol.

A new tool should be discoverable through the Tool Registry.

A new AI provider should become available through a provider adapter.

This allows the ecosystem to grow in multiple directions:

- More specialized agents.
- More reusable tools.
- More AI providers.
- More integrations.
- More business-specific capabilities.
- New workflows and execution strategies.

The core should remain stable while the ecosystem evolves.

---

# 21. The Long-Term Vision

Mosh aims to become more than an AI assistant.

It is intended to become an extensible operating environment for AI workers.

Imagine a business connecting its email, communication platforms, databases, applications, and internal systems.

It can then build a workforce around its actual operations.

A car rental company might use reservation, customer support, document processing, and financial agents.

A software company might use engineering, QA, DevOps, security, and research agents.

A marketing agency might use research, content, design, video production, and analytics agents.

The underlying infrastructure remains the same.

The workforce changes according to the business.

And when a new capability is required, Mosh has a path to develop it.

---

# 22. Architectural Principles

Mosh is guided by the following principles:

1. **Rust-native:** Rust is the primary foundation of the ecosystem.
2. **Modular:** Components should have clear responsibilities and boundaries.
3. **Agent-independent:** Agents should operate through standardized interfaces.
4. **Tool-reusable:** Tools should be shared capabilities rather than duplicated implementations.
5. **Provider-independent:** The ecosystem should not depend on one AI provider.
6. **Dynamic:** New agents, tools, and integrations should be registerable.
7. **Secure by design:** Permissions, isolation, and credential protection are fundamental.
8. **Observable:** Execution, resource usage, errors, and system health should be measurable.
9. **Resilient:** Failures should be detected and handled without unnecessarily stopping the entire ecosystem.
10. **Extensible:** The architecture should support capabilities that have not yet been imagined.
11. **Remembering:** The user's reviews and instructions are captured, stored, and recalled by a dedicated memory layer — every review becomes a rule the workforce never forgets.
12. **Contribute once, reuse everywhere:** Every built agent and tool is contributed to the repository through the cloud server and recorded in a manifest, so any future session finds and reuses it on GitHub instead of rebuilding it — and all keys and secrets stay on the cloud server, never in the local workspace.
13. **Skill-guided:** How-to is packaged as portable, reusable skills that Mosh loads by intent and can author anew from experience — skills extend know-how without rewriting the core or adding new agents.

---

# 23. Final Definition

**Mosh is a Rust-native AI workforce operating system with a central intelligent orchestrator, specialized autonomous agents, a reusable tool ecosystem and a portable skill layer of how-to playbooks, a dedicated memory layer that remembers every review and instruction, a cloud server that holds its keys and AI gateway and turns every built agent, tool, or skill into a permanent, reusable repository contribution, and the ability to engineer new agents, tools, and skills when its existing capabilities are insufficient.**

Its purpose is not simply to answer questions.

Its purpose is to understand objectives, organize work, coordinate intelligent workers, execute real operations, verify results, and continuously expand its capabilities.

**One brain. A growing workforce. An extensible ecosystem.**

---

# 24. Running `mosh-desk` & `mosh-brain` (Pure Rust)

- **`mosh-brain` (`server/`)** — Cloud/leader Rust Actix-web brain (`:8080`) hosting orchestration planning (`POST /api/orchestrate/plan`), streaming chat, workforce agents (`coder`, `ui_builder`, `qa`, `analyst`, `writer`, `summarizer`, `translator`, `explainer`, `operator`, `security`, `docs`, `research`, `support`), and 30 reusable tools.
- **`mosh-desk` (`mosh-desk/`)** — Local Rust-served AI workspace (`:3000`, zero TypeScript) with a geometric M identity, centered command input, and shared monochrome light/dark themes. [Workspace guide](mosh-desk/README.md). Features:
  - **Command-first navigation** — Home, Agents, and Activity in a narrow icon rail (bottom navigation on mobile). Tools and project files open from Home; connection and persistent Light / Dark / System preferences live in Settings.
  - **Skill uploads & local memory** (`.mosh-desk/skills/` and `.mosh-desk/memory/<chat_id>.json`).
  - **Permission-gated `/agents` installs** — checks local `/agents/<id>/manifest.json` and asks user permission before downloading missing agents from GitHub (`registry/agents/<id>/manifest.json`).
  - **Single `/agents` local gateway (`POST /agents`)** — every local agent sends requests exclusively to `mosh-desk`'s `/agents` URL; `mosh-desk` injects saved local memory + uploaded skills, calls `mosh-brain`, and merges sequential outputs with live inline SVG integration diagrams.

```bash
# Run mosh-desk on http://0.0.0.0:3000 (defaults to Mosh Brain on Render)
make desk

# Or run both locally:
make server                                      # mosh-brain on :8080
MOSH_BRAIN_URL=http://127.0.0.1:8080 make desk   # mosh-desk on :3000
```

---

*Mosh — Build your own AI workforce.*

### Long answers and streaming reliability

- The brain explicitly requests up to **16,384 completion tokens** per model call instead of relying on a provider default. Override with `GROQ_MAX_COMPLETION_TOKENS` (1–65,536); choose a value supported by your configured model. Reasoning tokens may share this budget.
- If the model reports `finish_reason: "length"`, chat and non-streaming agent replies request up to **three continuations**. This is bounded, not unlimited; if the limit is still reached, chat preserves the partial text and shows an error instead of pretending it finished.
- `mosh-desk` no longer caps an entire chat response at 60 seconds. Brain and desk use 90-second **idle** read timeouts, and streamed chat responses include 15-second SSE heartbeats to keep proxies active while waiting.
- UTF-8 and SSE frames are buffered across network chunks. Unexpected disconnects and model errors remain visible without replacing the answer already received.
- CI runs an offline mock-model regression covering large Unicode replies, token-limit continuation, a stream lasting over 60 seconds, and interrupted-answer persistence. This does not require a real provider key.
