# Pompei — Build Plan

This file divides the Pompei project into ordered build phases. Each phase lists the
files to create, what it depends on, and the milestone to hit before moving on.

Phases are sequenced so dependencies are satisfied before a layer is built:
**foundation → protocols → core → infrastructure → AI → tools → agents → memory / skills →
factories → cloud → integrations → delivery**. Build in order; a phase is done when its
files compile, its milestone is met, and it does not break earlier phases.

## Phase overview

| # | Phase | Depends on | Files |
|---|---|---|---|
| 1 | Foundation | — | `shared/*`, root scaffolding |
| 2 | Protocols | 1 | `protocols/*` |
| 3 | Pompei Core | 1, 2 | `core/*` |
| 4 | Runtime Infrastructure | 1, 2 | `runtime/*` |
| 5 | Security & Storage | 1, 2 | `security/*`, `storage/*` |
| 6 | AI Infrastructure | 1, 2, 5 | `ai/*` |
| 7 | Tool Ecosystem | 4, 5 | `tools/*` |
| 8 | Initial Agent Workforce | 3, 4, 5, 6, 7 | `agents/*` |
| 9 | Memory Layer | 3, 5 | `memory/*` |
| 10 | Skill Layer | 3 | `skills/*` |
| 11 | Factories | 3, 7, 8, 9, 10 | `factories/*` |
| 12 | Cloud Server | 5, 6, 11 | `cloud/*` |
| 13 | Integrations, Apps & Delivery | all | `integrations/*`, `apps/*`, `tests/*`, `docs/*`, `scripts/*`, `deployments/*` |

---

## Phase 1 — Foundation

**Goal:** the shared language and project scaffolding every other crate depends on.

**Depends on:** none

**Files:**
- `shared/pompei-common/` — common utilities
- `shared/pompei-config/` — configuration loading
- `shared/pompei-errors/` — error types
- `shared/pompei-logging/` — logging and diagnostics
- `shared/pompei-types/` — core domain types
- Root: `Cargo.toml`, `Cargo.lock`, `.env.example`, `.gitignore`, `LICENSE`

**Milestone:** the workspace compiles with the shared crates; types and config are reusable across all layers.

---

## Phase 2 — Protocols

**Goal:** the communication contracts every component speaks.

**Depends on:** 1

**Files:**
- `protocols/agent-protocol/`
- `protocols/tool-protocol/`
- `protocols/task-protocol/`
- `protocols/event-protocol/`

**Milestone:** message, task, and event schemas are defined and serializable; agents, tools, and the bus share one contract.

---

## Phase 3 — Pompei Core

**Goal:** the central brain — understanding, planning, orchestration, and registries.

**Depends on:** 1, 2

**Files:**
- `core/pompei-core/`
- `core/pompei-planner/`
- `core/pompei-orchestrator/`
- `core/pompei-task-manager/`
- `core/pompei-agent-registry/`
- `core/pompei-tool-registry/`
- `core/pompei-workflow/`

**Milestone:** Pompei Core takes a request, plans it, assigns tasks, coordinates agents, and tracks execution through the registries.

---

## Phase 4 — Runtime Infrastructure

**Goal:** the execution backbone that runs and supervises the ecosystem.

**Depends on:** 1, 2

**Files:**
- `runtime/pompei-runtime/`
- `runtime/pompei-process/`
- `runtime/pompei-resources/`
- `runtime/pompei-scheduler/`
- `runtime/pompei-bus/`
- `runtime/pompei-sandbox/`
- `runtime/pompei-observer/`

**Milestone:** processes start/stop/monitor, tasks are scheduled, and a sandbox + communication bus work.

---

## Phase 5 — Security & Storage

**Goal:** permissions, credentials, audit, policies, and persistent storage.

**Depends on:** 1, 2

**Files:**
- `security/pompei-guard/`
- `security/pompei-permissions/`
- `security/pompei-credentials/`
- `security/pompei-audit/`
- `security/pompei-policies/`
- `storage/pompei-storage/`
- `storage/pompei-migrations/`
- `storage/pompei-cache/`

**Milestone:** least-privilege permission checks, audited actions, and a working database with migrations.

---

## Phase 6 — AI Infrastructure

**Goal:** provider-agnostic AI — gateway, model routing, quotas, credential vault, fallback.

**Depends on:** 1, 2, 5 (the credential vault builds on security)

**Files:**
- `ai/pompei-ai-core/`
- `ai/pompei-provider-registry/`
- `ai/pompei-provider-gateway/`
- `ai/pompei-model-registry/`
- `ai/pompei-model-router/`
- `ai/pompei-quota-manager/`
- `ai/pompei-credential-vault/`
- `ai/pompei-ai-fallback/`
- `ai/pompei-ai-observer/`

**Milestone:** agents request an AI capability and the gateway routes to a provider with quota and fallback, keys protected.

---

## Phase 7 — Tool Ecosystem

**Goal:** the reusable technical capabilities agents use.

**Depends on:** 4, 5

**Files:**
- `tools/system/` — Shell Executor, File Manager, Process Manager, Environment Manager, Scheduler, System Monitor, Package Manager, Archive Manager
- `tools/web/` — Web Search, Web Scraper, Website Crawler, Browser Controller, URL Reader, Search Engine Analyzer, Website Screenshot, Research Source Validator
- `tools/development/` — Git Manager, GitHub Manager, Code Editor, Code Analyzer, Code Runner, Dependency Analyzer, API Tester, Database Manager
- `tools/testing/` — Unit Test Runner, E2E Test Runner, Bug Reproducer, Performance Tester
- `tools/security/` — Vulnerability Scanner, Permission Auditor, Log Analyzer
- `tools/documents/` — PDF Reader, OCR Engine, Document Generator, Spreadsheet Processor
- `tools/media/` — Image Processor, Image Analyzer, Video Processor, Audio Processor
- `tools/data/` — Data Analyzer, Chart Generator
- `tools/communication/` — Email Manager, WhatsApp Connector, Instagram Connector, Webhook Manager, API Integration Builder, Notification Manager
- `tools/integrations/`

**Milestone:** tools are registered in the Tool Registry and callable by agents with permission checks.

---

## Phase 8 — Initial Agent Workforce

**Goal:** the ten specialized agents.

**Depends on:** 3, 4, 5, 6, 7

**Files:**
- `agents/software-engineer/`
- `agents/qa-tester/`
- `agents/document-intelligence/`
- `agents/data-analyst/`
- `agents/computer-operator/`
- `agents/devops-engineer/`
- `agents/security-auditor/`
- `agents/communication-agent/`
- `agents/video-producer/`
- `agents/deep-researcher/`

**Milestone:** each agent starts, stops, reports status, and executes a task through the standard lifecycle interface.

---

## Phase 9 — Memory Layer

**Goal:** persistent user memory and the Memory Agent.

**Depends on:** 3, 5

**Files:**
- `memory/pompei-memory/` — the memory folder + files (conversations, reviews, notes)
- `memory/pompei-memory-agent/` — the Memory Agent + its own database

**Milestone:** reviews are captured as **thing + situation + Pompei note**; the Memory Agent answers Pompei's requests from its own database.

---

## Phase 10 — Skill Layer

**Goal:** portable how-to skills and the Skill Registry.

**Depends on:** 3

**Files:**
- `skills/core/`
- `skills/security/`
- `skills/ux/`
- `skills/engineering/`
- `skills/delivery/`
- `skills/platform/`
- `skills/quality/`

**Milestone:** skills are registered, selected by intent, and composable; a skill can be loaded and followed end-to-end.

---

## Phase 11 — Factories

**Goal:** create and validate new agents, tools, and skills.

**Depends on:** 3, 7, 8, 9, 10

**Files:**
- `factories/agent-factory/`
- `factories/tool-factory/`
- `factories/skill-factory/`
- `factories/agent-builder/`
- `factories/tool-builder/`
- `factories/skill-builder/`
- `factories/validation-engine/`

**Milestone:** Pompei builds, tests, validates, and registers a new agent/tool/skill, then contributes it via the cloud server.

---

## Phase 12 — Cloud Server

**Goal:** the cloud-hosted keys vault, AI gateway, and contribution hub.

**Depends on:** 5, 6, 11

**Files:**
- `cloud/pompei-cloud-server/` — keys vault + AI gateway + contribution hub, the `pompei` account PAT, and the manifest

**Milestone:** the server holds the keys, serves the AI gateway, and opens a PR to the repository when Pompei contributes a built capability; the manifest lets future sessions find it on GitHub without wasting tokens.

---

## Phase 13 — Integrations, Apps & Delivery

**Goal:** external connections, user entry points, and everything that ships.

**Depends on:** all

**Files:**
- `integrations/github/`, `integrations/gmail/`, `integrations/whatsapp/`, `integrations/instagram/`, `integrations/databases/`, `integrations/external-apis/`
- `apps/pompei-server/`, `apps/pompei-cli/`, `apps/pompei-dashboard/`
- `tests/integration/`, `tests/end-to-end/`, `tests/performance/`, `tests/security/`, `tests/fixtures/`
- `docs/architecture/`, `docs/agents/`, `docs/tools/`, `docs/protocols/`, `docs/security/`, `docs/providers/`, `docs/decisions/`
- `scripts/development/`, `scripts/testing/`, `scripts/deployment/`
- `deployments/docker/`, `deployments/local/`, `deployments/production/`

**Milestone:** Pompei is usable end-to-end — server + CLI + dashboard, integrations connected, tests passing, docs written, and deployable.

---

## Build order note

Build the phases in order. Foundation and protocols must be stable before anything else;
the factories and the cloud server come late because they depend on the agents, tools, and
skills they manage. Memory and skills are intentionally early-ish (after agents) because
they are the lightweight "super power" layers that compound across sessions.
