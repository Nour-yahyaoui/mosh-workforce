# pompei-workforce


# Pompei

### The AI Workforce Operating System

**An AI ecosystem that can understand work, coordinate intelligent agents, use tools, and build new capabilities when they are missing.**

---

## 1. Introduction

Pompei is a Rust-native AI workforce operating system designed to help individuals and businesses build, manage, and operate their own teams of AI agents.

Rather than being a single chatbot or a collection of disconnected AI assistants, Pompei is designed as a complete ecosystem.

At its center is **Pompei Core**, the central intelligence responsible for understanding requests, planning work, coordinating agents, managing tools, and overseeing execution.

Around it is a dynamic workforce of specialized AI agents. Each agent has a particular responsibility, its own capabilities, and access to authorized tools.

But Pompei goes further than simply coordinating existing agents.

When a required capability does not exist, Pompei can use its Agent Factory and Tool Factory to engineer new agents and tools, test them, and integrate them into its ecosystem.

The long-term vision is simple:

> Don't adapt your business to a fixed collection of AI agents. Build an AI workforce around your business.

---

## 2. The Problem Pompei Wants to Solve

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

Pompei aims to bring these capabilities together.

It provides a central intelligence, specialized agents, reusable tools, integrations, and an extensible system capable of developing additional capabilities.

---

## 3. The Core Concept

Pompei consists of several interconnected layers.

| Component | Responsibility |
|---|---|
| Pompei Core | Central brain and orchestration |
| Agent Workforce | Specialized AI workers |
| Tool Ecosystem | Reusable technical capabilities |
| Agent Factory | Creation and management of agents |
| Tool Factory | Creation and management of tools |
| AI Infrastructure | Providers, models, routing, and quotas |
| Runtime Infrastructure | Processes, resources, communication, and execution |
| Security Layer | Permissions, isolation, credentials, and approvals |
| Management Interface | Configuration, monitoring, and administration |

These components are designed to work together while remaining modular.

---

# 4. Pompei Core — The Central Brain

Pompei Core is the central intelligence of the entire ecosystem.

It acts as the orchestrator, planner, coordinator, and lead engineer.

It is responsible for understanding what the user wants and determining how to accomplish it.

### Its responsibilities

**Understanding requests**

Pompei receives a request, understands the objective, identifies missing information, and asks the user for clarification when necessary.

**Planning**

It decomposes complex requests into smaller tasks and determines which tasks depend on others.

**Decision-making**

For every task, Pompei decides whether to:

- Execute the task directly.
- Use an existing tool.
- Delegate the task to a specialized agent.
- Coordinate multiple agents.
- Create a missing tool.
- Create a new specialized agent.

**Orchestration**

Pompei assigns tasks, manages dependencies, coordinates parallel execution, tracks progress, and handles failures.

**Verification**

It checks whether the results satisfy the original request before presenting the final outcome.

**Ecosystem management**

Pompei can discover, install, launch, stop, update, monitor, and remove agents and tools through controlled management interfaces.

### Example

A business owner asks:

"Analyze my competitors, compare their websites, and create a report explaining how I can improve my business."

Pompei might:

1. Understand the business and identify the required information.
2. Delegate competitor research to Deep Researcher.
3. Ask Computer Operator to inspect relevant websites.
4. Ask Data Analyst to organize and compare collected information.
5. Ask Document Intelligence to generate the report.
6. Review the results and deliver the final report.

The user makes one request. Pompei coordinates the workforce.

---

# 5. The Initial AI Workforce

Pompei begins with ten specialized agents.

Each agent is designed to solve a particular category of problems. Agents can operate independently or be coordinated by Pompei.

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

---

# 6. Agents and Tools — Two Different Concepts

Agents and tools are not the same thing.

Understanding this distinction is essential to understanding Pompei.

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

Pompei uses a centralized tool registry to make capabilities discoverable and reusable.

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

### G. Pompei Ecosystem

48. Agent Manager
49. Tool Builder
50. Agent Communication

This is the initial capability map, not a limitation on what the ecosystem can eventually support.

---

# 8. Agent Factory — Building New AI Workers

One of Pompei's most important capabilities is its Agent Factory.

The Agent Factory is responsible for creating new specialized agents when the existing workforce does not have the required expertise or functionality.

Pompei should not create a new agent unnecessarily. It first checks whether an existing agent can accomplish the task.

When a new agent is genuinely required, the process can look like this:

1. Identify the missing capability.
2. Define the agent's purpose and responsibilities.
3. Design its architecture and interface.
4. Select the tools and AI capabilities it needs.
5. Implement the agent.
6. Test it in an isolated environment.
7. Verify its behavior and permissions.
8. Register it in the Agent Registry.
9. Make it available to Pompei and authorized users.

### Example

A company rents vehicles and wants an agent dedicated to managing vehicle reservations.

The initial workforce does not have a dedicated Reservation Agent.

Pompei can identify this missing capability and use the Agent Factory to create a specialized agent with access to authorized reservation APIs, customer information, and scheduling tools.

The new agent becomes part of the workforce.

The ecosystem grows without requiring the entire core architecture to be rewritten.

---

# 9. Tool Factory — Building New Capabilities

The Tool Factory is responsible for creating reusable tools.

Sometimes an agent has the necessary intelligence but cannot perform a task because the required technical capability does not exist.

For example, an agent may need to communicate with a particular business API, but Pompei does not yet have a compatible integration.

Instead of permanently hardcoding this integration into the agent, Pompei can use the Tool Factory.

The process:

1. Identify the missing technical capability.
2. Define the tool's input and output schemas.
3. Design its interface and permission requirements.
4. Implement the tool.
5. Test it independently.
6. Validate its security and behavior.
7. Register it in the Tool Registry.
8. Make it available to authorized agents.

### Why this matters

Agents should not need to implement the same integrations independently.

A newly created tool can become a shared capability for the entire ecosystem.

This makes Pompei progressively more extensible.

---

# 10. Agent Communication and Coordination

Agents need a standard way to communicate with Pompei and exchange task information.

Pompei acts as the primary coordinator.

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

Pompei monitors these states and uses them to manage execution and recovery.

---

# 11. AI Infrastructure — Providers and Models

Pompei should not depend on a single AI provider.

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

The Provider Gateway provides a unified interface between Pompei and external or local AI providers.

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

If a provider becomes unavailable or reaches its permitted quota, Pompei can attempt another compatible provider.

Local inference can also provide an alternative when configured.

### Credential management

Provider credentials are managed centrally.

The system supports adding, testing, enabling, disabling, and monitoring provider configurations.

Secrets must be encrypted and protected from agents that do not need access to them.

The `.env` file is intended for initial configuration, not as the permanent storage mechanism for credentials added at runtime.

---

# 12. Rust-Native Architecture

Rust is the foundation of Pompei.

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

# 13. Internal Runtime and Infrastructure

Pompei needs a reliable execution environment to operate many independent agents and tools.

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

These systems allow Pompei to operate as an organized ecosystem rather than a collection of unrelated processes.

---

# 14. Security and Permissions

Security is a fundamental part of Pompei's architecture.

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

# 15. Complete Project Structure

The following is the intended logical repository structure. It represents the architecture of the project, not a claim that every directory or module has already been implemented.

```text
pompei/
│
├── README.md
├── Cargo.toml
├── Cargo.lock
├── .env.example
├── .gitignore
├── LICENSE
│
├── apps/
│   ├── pompei-server/
│   ├── pompei-cli/
│   └── pompei-dashboard/
│
├── core/
│   ├── pompei-core/
│   ├── pompei-planner/
│   ├── pompei-orchestrator/
│   ├── pompei-task-manager/
│   ├── pompei-agent-registry/
│   ├── pompei-tool-registry/
│   └── pompei-workflow/
│
├── runtime/
│   ├── pompei-runtime/
│   ├── pompei-process/
│   ├── pompei-resources/
│   ├── pompei-scheduler/
│   ├── pompei-bus/
│   ├── pompei-sandbox/
│   └── pompei-observer/
│
├── ai/
│   ├── pompei-ai-core/
│   ├── pompei-provider-registry/
│   ├── pompei-provider-gateway/
│   ├── pompei-model-registry/
│   ├── pompei-model-router/
│   ├── pompei-quota-manager/
│   ├── pompei-credential-vault/
│   ├── pompei-ai-fallback/
│   └── pompei-ai-observer/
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
│   ├── agent-builder/
│   ├── tool-builder/
│   └── validation-engine/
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
│   ├── pompei-guard/
│   ├── pompei-permissions/
│   ├── pompei-credentials/
│   ├── pompei-audit/
│   └── pompei-policies/
│
├── storage/
│   ├── pompei-storage/
│   ├── pompei-migrations/
│   └── pompei-cache/
│
├── shared/
│   ├── pompei-common/
│   ├── pompei-config/
│   ├── pompei-errors/
│   ├── pompei-logging/
│   └── pompei-types/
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
└── deployments/
    ├── docker/
    ├── local/
    └── production/
```

### What these directories represent

**apps/** contains the entry points through which users and administrators interact with Pompei.

**core/** contains the central intelligence, planning, task management, orchestration, and registries.

**runtime/** contains the infrastructure responsible for running and supervising the ecosystem.

**ai/** contains the provider abstraction, model selection, quota management, and AI-related infrastructure.

**agents/** contains the specialized AI workers.

**factories/** contains the systems responsible for creating and validating new agents and tools.

**tools/** contains reusable technical capabilities.

**protocols/** defines the common communication formats and interfaces.

**integrations/** connects Pompei to external platforms and services.

**security/** contains authorization, permissions, credential protection, and auditing.

**storage/** handles persistent data and database infrastructure.

**shared/** contains common types, configuration, errors, and utilities.

**tests/** contains automated verification across the project.

**docs/** contains technical documentation and architectural decisions.

**scripts/** and **deployments/** contain development, testing, and deployment support.

---

# 16. How a Complete Request Travels Through Pompei

Consider this request:

"Build a website for my company, test it, and deploy it."

A possible execution flow:

```text
                  USER REQUEST
                       |
                       v
                  POMPEI CORE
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

Pompei can run independent tasks in parallel, wait for dependencies, retry recoverable failures, or ask the user for additional information.

Sensitive actions, such as deploying to production, can require approval.

---

# 17. Extensibility and Dynamic Growth

Pompei is not designed around a permanently fixed list of agents and tools.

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

# 18. The Long-Term Vision

Pompei aims to become more than an AI assistant.

It is intended to become an extensible operating environment for AI workers.

Imagine a business connecting its email, communication platforms, databases, applications, and internal systems.

It can then build a workforce around its actual operations.

A car rental company might use reservation, customer support, document processing, and financial agents.

A software company might use engineering, QA, DevOps, security, and research agents.

A marketing agency might use research, content, design, video production, and analytics agents.

The underlying infrastructure remains the same.

The workforce changes according to the business.

And when a new capability is required, Pompei has a path to develop it.

---

# 19. Architectural Principles

Pompei is guided by the following principles:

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

---

# 20. Final Definition

**Pompei is a Rust-native AI workforce operating system with a central intelligent orchestrator, specialized autonomous agents, a reusable tool ecosystem, and the ability to engineer new agents and tools when its existing capabilities are insufficient.**

Its purpose is not simply to answer questions.

Its purpose is to understand objectives, organize work, coordinate intelligent workers, execute real operations, verify results, and continuously expand its capabilities.

**One brain. A growing workforce. An extensible ecosystem.**

---

*Pompei — Build your own AI workforce.*
