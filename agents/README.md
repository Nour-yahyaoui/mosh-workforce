# Local Mosh Agents (`/agents`)

This folder holds the **locally installed Mosh agents** managed by `mosh-desk`.

- On a fresh checkout, `/agents` starts empty (aside from this `README.md`).
- When a request in `mosh-desk` requires one or more specialized agents (for example `coder`, `ui_builder`, `qa`), `mosh-desk` checks `/agents/<id>/manifest.json`.
- If any required agent is missing, `mosh-desk` asks for your permission first, downloads its package from GitHub (`Nour-yahyaoui/mosh-workforce/registry/agents/<id>`) into `/agents/<id>/`, and runs each agent sequentially.
- Every local agent has **only one outbound gateway**: the local `mosh-desk` endpoint `POST /agents`, where `mosh-desk` attaches saved local memory and uploaded skill files before consulting `mosh-brain`.
