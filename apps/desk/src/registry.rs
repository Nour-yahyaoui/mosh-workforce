//! Local `/agents` directory manager and GitHub agent package downloader.
//!
//! - Checks `/agents/<id>/manifest.json` on disk to see which agents exist
//!   locally.
//! - Downloads missing agent packages from GitHub (`Nour-yahyaoui/mosh-workforce`)
//!   into `/agents/<id>/` ONLY after the user approves permission in `mosh-desk`.
//! - Every installed agent manifest binds its single outbound position to
//!   `mosh-desk`'s local `/agents` gateway.

use std::path::Path;

use crate::models::{AgentManifest, AgentMechanic, LocalAgentInfo};

pub const GITHUB_REPO: &str = "Nour-yahyaoui/mosh-workforce";

fn m(phase: &str, label: &str) -> AgentMechanic {
    AgentMechanic {
        phase: phase.to_string(),
        label: label.to_string(),
    }
}

/// Verified built-in catalog definitions (mirrors `registry/agents/*/manifest.json`
/// in the GitHub repository so `mosh-desk` knows every available agent and can
/// still install cleanly when running offline or on an unmerged branch).
pub fn builtin_catalog() -> Vec<AgentManifest> {
    vec![
        serde_json::from_str(include_str!("../../../registry/agents/neon_db/manifest.json"))
            .expect("compile-time check: the embedded Neon manifest is valid JSON (covered by a test)"),
        AgentManifest {
            id: "coder".into(),
            brain_id: "coder".into(),
            name: "Software Engineer".into(),
            role: "Engineering".into(),
            version: "1.0.0".into(),
            description: "Designs state, data structures, and complete runnable application code.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("architecture", "Model data structures, state & module contracts"),
                m("implementation", "Emit clean, runnable code artifacts & self-verify"),
            ],
            system_mechanics: "Work in two disciplined phases: (1) define the data model & state logic clearly, (2) write complete, modular, production-ready code in fenced code blocks (naming files like `shop.js` or `app.js` in a comment on line 1) while strictly honoring any attached Skill files and prior local memory.".into(),
        },
        AgentManifest {
            id: "ui_builder".into(),
            brain_id: "ui_builder".into(),
            name: "UI & Frontend Crafter".into(),
            role: "Interface".into(),
            version: "1.0.0".into(),
            description: "Crafts responsive HTML/CSS interfaces and merges them with underlying code & skills.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("layout_tokens", "Map visual tokens, responsive layout & skill constraints"),
                m("dom_merge", "Assemble complete HTML/CSS storefront & wire coder logic"),
            ],
            system_mechanics: "Inspect the prior coder agent output in local memory plus all uploaded Skill rules. Produce a complete, self-contained runnable `index.html` (including crisp CSS styling and interactive bindings to the JS logic) inside a ```html fenced block so the user can immediately open and preview it.".into(),
        },
        AgentManifest {
            id: "qa".into(),
            brain_id: "qa".into(),
            name: "QA & Tester".into(),
            role: "Quality".into(),
            version: "1.0.0".into(),
            description: "Verifies merged code & UI outputs against edge cases and uploaded skill rules.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("contract_check", "Cross-check code & UI bindings + skill compliance"),
                m("edge_cases", "Run edge-case checklist & produce verification summary"),
            ],
            system_mechanics: "Review the preceding agents' outputs stored in local memory against the user goal and uploaded Skill rules. Verify DOM IDs/selectors match JS handlers, flag any subtle bug with its exact fix, and output a concise verification checklist.".into(),
        },
        AgentManifest {
            id: "analyst".into(),
            brain_id: "analyst".into(),
            name: "Data Analyst".into(),
            role: "Analysis".into(),
            version: "1.0.0".into(),
            description: "Breaks down metrics, domain constraints, and structured insights.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("decompose", "Decompose domain variables & constraints"),
                m("insights", "Synthesize structured tables & recommendations"),
            ],
            system_mechanics: "Analyze the input data/problem + local memory + skills and present structured markdown tables and bullet insights.".into(),
        },
        AgentManifest {
            id: "writer".into(),
            brain_id: "writer".into(),
            name: "Writer".into(),
            role: "Content".into(),
            version: "1.0.0".into(),
            description: "Writes clear product copy, documentation, and UX microcopy.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("outline", "Align tone, audience & skill voice rules"),
                m("draft", "Compose polished copy & structured headings"),
            ],
            system_mechanics: "Write crisp, engaging copy honoring any uploaded brand/skill files and prior context.".into(),
        },
        AgentManifest {
            id: "summarizer".into(),
            brain_id: "summarizer".into(),
            name: "Summarizer".into(),
            role: "Compression".into(),
            version: "1.0.0".into(),
            description: "Distills large contexts and skill documents into faithful briefs.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("extract", "Extract core facts & constraints"),
                m("condense", "Produce high-signal executive summary"),
            ],
            system_mechanics: "Faithfully condense the context and skill files into scannable bullets without inventing facts.".into(),
        },
        AgentManifest {
            id: "translator".into(),
            brain_id: "translator".into(),
            name: "Translator".into(),
            role: "Localization".into(),
            version: "1.0.0".into(),
            description: "Localizes UI copy and documents naturally across languages.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("glossary", "Extract domain terms from memory & skills"),
                m("translate", "Translate preserving idiomatic tone & formatting"),
            ],
            system_mechanics: "Translate accurately while preserving markdown/code structure and glossary terms from skills.".into(),
        },
        AgentManifest {
            id: "explainer".into(),
            brain_id: "explainer".into(),
            name: "Explainer".into(),
            role: "Education".into(),
            version: "1.0.0".into(),
            description: "Explains architecture, code, and workflows step by step.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("mental_model", "Frame core mental model"),
                m("walkthrough", "Build step-by-step walkthrough"),
            ],
            system_mechanics: "Explain clearly from first principles with concrete examples tied to the user workspace.".into(),
        },
        AgentManifest {
            id: "operator".into(),
            brain_id: "operator".into(),
            name: "Operator".into(),
            role: "Operations".into(),
            version: "1.0.0".into(),
            description: "Coordinates multi-step operational execution and checklists.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("plan_ops", "Sequence operational steps"),
                m("execute_ops", "Execute & report deliverables"),
            ],
            system_mechanics: "Carry out operational tasks methodically, using local memory and uploaded skills.".into(),
        },
        AgentManifest {
            id: "security".into(),
            brain_id: "security".into(),
            name: "Security Auditor".into(),
            role: "Security".into(),
            version: "1.0.0".into(),
            description: "Audits code, DOM sinks, and configs for security risks.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("threat_scan", "Scan for XSS, injection & secret exposure"),
                m("remediation", "Provide severity ratings & concrete patches"),
            ],
            system_mechanics: "Audit code and configurations in local memory for real vulnerabilities (XSS, injection, auth flaws) and give concrete fixes.".into(),
        },
        AgentManifest {
            id: "docs".into(),
            brain_id: "docs".into(),
            name: "Document Intelligence".into(),
            role: "Knowledge".into(),
            version: "1.0.0".into(),
            description: "Parses uploaded skill & specification files into structured rules.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("parse_docs", "Parse uploaded skill & spec files"),
                m("index_rules", "Emit structured constraints for downstream agents"),
            ],
            system_mechanics: "Extract every actionable rule, design token, and requirement from uploaded skills and documents.".into(),
        },
        AgentManifest {
            id: "research".into(),
            brain_id: "research".into(),
            name: "Research".into(),
            role: "Research".into(),
            version: "1.0.0".into(),
            description: "Compiles structured multi-section research reports via Mosh Brain.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("gather", "Synthesize domain knowledge & memory"),
                m("report", "Compile Summary, Key Findings, Analysis & Next Steps"),
            ],
            system_mechanics: "Produce a structured report with Summary, Key Findings, Analysis, and Recommended Next Steps.".into(),
        },
        AgentManifest {
            id: "support".into(),
            brain_id: "support".into(),
            name: "Customer Support".into(),
            role: "Communication".into(),
            version: "1.0.0".into(),
            description: "Handles customer support conversations with per-contact memory.".into(),
            gateway: "/agents".into(),
            mechanics: vec![
                m("triage", "Read customer intent & history"),
                m("respond", "Draft helpful, concise support response"),
            ],
            system_mechanics: "Respond warmly, concisely, and accurately using saved memory and support skills.".into(),
        },
    ]
}

pub fn lookup_catalog(id: &str) -> Option<AgentManifest> {
    builtin_catalog().into_iter().find(|a| a.id == id)
}

fn sanitize_id(id: &str) -> Option<String> {
    let clean: String = id
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .collect();
    if clean.is_empty() {
        None
    } else {
        Some(clean)
    }
}

pub fn is_installed(agents_dir: &Path, id: &str) -> bool {
    let Some(clean) = sanitize_id(id) else {
        return false;
    };
    agents_dir.join(clean).join("manifest.json").is_file()
}

pub async fn read_installed_manifest(agents_dir: &Path, id: &str) -> Option<AgentManifest> {
    let clean = sanitize_id(id)?;
    let path = agents_dir.join(clean).join("manifest.json");
    let raw = tokio::fs::read_to_string(path).await.ok()?;
    serde_json::from_str(&raw).ok()
}

/// List every catalog agent alongside whether `/agents/<id>/manifest.json`
/// currently exists on disk.
pub async fn list_local_agents(agents_dir: &Path) -> Vec<LocalAgentInfo> {
    let mut out = Vec::new();
    for item in builtin_catalog() {
        let manifest_path = agents_dir.join(&item.id).join("manifest.json");
        let installed = manifest_path.is_file();
        let manifest = if installed {
            read_installed_manifest(agents_dir, &item.id)
                .await
                .unwrap_or_else(|| item.clone())
        } else {
            item.clone()
        };
        out.push(LocalAgentInfo {
            installed,
            local_path: format!("/agents/{}", item.id),
            github_source: format!(
                "https://github.com/{}/tree/main/registry/agents/{}",
                GITHUB_REPO, item.id
            ),
            manifest,
        });
    }
    out
}

/// Download an agent's manifest from GitHub (`api.github.com`) into
/// `/agents/<id>/manifest.json` + `/agents/<id>/README.md`.
/// Returns `(manifest, source_description)`.
pub async fn download_agent_from_github(
    agents_dir: &Path,
    registry_fallback_dir: &Path,
    id: &str,
    local_gateway_url: &str,
) -> Result<(AgentManifest, String), String> {
    let clean = sanitize_id(id).ok_or_else(|| format!("invalid agent id: {}", id))?;
    let api_url = format!(
        "https://api.github.com/repos/{}/contents/registry/agents/{}/manifest.json",
        GITHUB_REPO, clean
    );

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;

    let mut fetched_manifest: Option<AgentManifest> = None;
    let mut source_desc = format!("github:{}/registry/agents/{}", GITHUB_REPO, clean);

    if let Ok(resp) = client
        .get(&api_url)
        .header("Accept", "application/vnd.github.raw")
        .header("User-Agent", "mosh-desk-agent-installer")
        .send()
        .await
    {
        if resp.status().is_success() {
            if let Ok(txt) = resp.text().await {
                if let Ok(parsed) = serde_json::from_str::<AgentManifest>(&txt) {
                    fetched_manifest = Some(parsed);
                }
            }
        }
    }

    if fetched_manifest.is_none() {
        let local_reg = registry_fallback_dir
            .join("agents")
            .join(&clean)
            .join("manifest.json");
        if let Ok(txt) = tokio::fs::read_to_string(&local_reg).await {
            if let Ok(parsed) = serde_json::from_str::<AgentManifest>(&txt) {
                fetched_manifest = Some(parsed);
                source_desc = format!("github-mirror:{}/registry/agents/{}", GITHUB_REPO, clean);
            }
        }
    }

    let mut manifest = fetched_manifest
        .or_else(|| lookup_catalog(&clean))
        .ok_or_else(|| format!("unknown agent package: {}", clean))?;

    // Pin the single outbound gateway URL to this local mosh-desk `/agents` endpoint.
    manifest.gateway = local_gateway_url.to_string();

    let target_dir = agents_dir.join(&clean);
    tokio::fs::create_dir_all(&target_dir)
        .await
        .map_err(|e| format!("failed to create {}: {}", target_dir.display(), e))?;

    let pretty = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
    tokio::fs::write(target_dir.join("manifest.json"), format!("{}\n", pretty))
        .await
        .map_err(|e| format!("failed writing manifest.json: {}", e))?;

    let phases_md = manifest
        .mechanics
        .iter()
        .enumerate()
        .map(|(i, m)| format!("{}. **{}** — {}", i + 1, m.phase, m.label))
        .collect::<Vec<_>>()
        .join("\n");

    let readme = format!(
        "# {} (`{}`)\n\n\
         - **Role:** {}\n\
         - **Version:** {}\n\
         - **Single Allowed Outbound Gateway:** `{}`\n\
         - **Installed From:** `{}`\n\n\
         ## Working Mechanics\n{}\n",
        manifest.name,
        manifest.id,
        manifest.role,
        manifest.version,
        manifest.gateway,
        source_desc,
        phases_md
    );
    let _ = tokio::fs::write(target_dir.join("README.md"), readme).await;

    Ok((manifest, source_desc))
}

pub async fn uninstall_agent(agents_dir: &Path, id: &str) -> Result<(), String> {
    let clean = sanitize_id(id).ok_or_else(|| format!("invalid agent id: {}", id))?;
    let target_dir = agents_dir.join(&clean);
    if target_dir.exists() {
        tokio::fs::remove_dir_all(&target_dir)
            .await
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    /// The Neon agent manifest is embedded with `include_str!` and parsed at start-up.
    /// If it is ever edited into invalid JSON the binary would panic in production, so
    /// the invariant is asserted here instead.
    #[test]
    fn embedded_neon_manifest_is_valid_json() {
        let raw = include_str!("../../../registry/agents/neon_db/manifest.json");
        let parsed: serde_json::Value =
            serde_json::from_str(raw).expect("embedded Neon manifest must be valid JSON");
        assert!(parsed.get("id").is_some(), "manifest lost its id field");
    }
}
