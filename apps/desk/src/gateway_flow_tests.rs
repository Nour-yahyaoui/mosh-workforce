//! The desk's whole local-agent flow, end to end.
//!
//! This lives beside `lib.rs` rather than inside it because `lib.rs` has a 400-line budget,
//! and it is a child module rather than a `tests/` integration test because it needs the
//! crate's private modules. Nothing here talks to a network.

use crate::models::LocalAgentGatewayRequest;
use crate::storage::DeskStorage;
use crate::{orchestrator, registry, ui};
use std::path::PathBuf;
use uuid::Uuid;

#[tokio::test]
async fn full_local_agents_skill_and_memory_flow() {
    let tmp = std::env::temp_dir().join(format!("mosh-desk-test-{}", Uuid::new_v4()));
    let data_dir = tmp.join("data");
    let agents_dir = tmp.join("agents");
    let registry_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|app_dir| app_dir.parent())
        .map(|root| root.join("registry"))
        .expect("repository root");

    let storage = DeskStorage::init(data_dir, agents_dir.clone(), registry_dir.clone())
        .await
        .expect("storage init");
    // Point brain_url to an unused localhost port so tests run fast & offline.
    storage
        .update_config(Some("http://127.0.0.1:9".into()), None, Some("tester".into()))
        .await;

    // 1. Upload a skill file and create a new chat.
    let skill = storage
        .save_skill("shop-theme.md", "# Brand Skill\nUse #2dd4bf teal accents and clean cards.")
        .await;
    let chat = storage.create_chat(String::new(), "New chat").await;
    storage
        .append_memory_turn(
            &chat.id,
            "user",
            "User",
            "Build a small JavaScript HTML shop",
            std::slice::from_ref(&skill.id),
        )
        .await;

    // 2. Plan with brain fallback -> must select `coder`, `ui_builder`, and `qa`.
    let plan = orchestrator::fallback_plan(
        "Build a small JavaScript HTML shop",
        std::slice::from_ref(&skill),
    );
    assert_eq!(plan.mode, "orchestrate");
    let ids: Vec<&str> = plan.agents.iter().map(|a| a.id.as_str()).collect();
    assert!(ids.contains(&"coder"));
    assert!(ids.contains(&"ui_builder"));

    // 3. `/agents` starts empty -> proposal MUST ask permission before downloading!
    let proposal = orchestrator::create_run_proposal(
        &storage,
        &chat.id,
        plan,
        std::slice::from_ref(&skill),
        3000,
    )
    .await;
    assert!(proposal.needs_download_permission);
    assert!(proposal.missing_agents.contains(&"coder".to_string()));
    assert!(proposal.missing_agents.contains(&"ui_builder".to_string()));

    // 4. Calling `/agents` gateway BEFORE permission/download must fail cleanly.
    let unapproved = orchestrator::handle_local_agent_gateway(
        &storage,
        LocalAgentGatewayRequest {
            agent_id: "coder".into(),
            chat_id: chat.id.clone(),
            run_id: Some(proposal.id.clone()),
            phase: "architecture".into(),
            task: "Build shop logic".into(),
            skill_ids: vec![skill.id.clone()],
        },
    )
    .await;
    assert!(unapproved.is_err());

    // 5. After permission, install `coder` and `ui_builder` into `/agents/<id>/`
    //    and run them one by one via `/agents` gateway with skills & saved memory!
    for id in ["coder", "ui_builder"] {
        let (m, _) = registry::download_agent_from_github(
            &agents_dir,
            &registry_dir,
            id,
            "http://127.0.0.1:3000/agents",
        )
        .await
        .expect("install agent");
        assert_eq!(m.gateway, "http://127.0.0.1:3000/agents");
        assert!(registry::is_installed(&agents_dir, id));
    }

    let coder_res = orchestrator::handle_local_agent_gateway(
        &storage,
        LocalAgentGatewayRequest {
            agent_id: "coder".into(),
            chat_id: chat.id.clone(),
            run_id: Some(proposal.id.clone()),
            phase: "architecture+implementation".into(),
            task: "Build modular JS shop state".into(),
            skill_ids: vec![skill.id.clone()],
        },
    )
    .await
    .expect("coder gateway call");
    assert!(coder_res.skills_injected.contains(&"shop-theme.md".to_string()));
    // Brain points at a dead port here, so no model answers. The desk must say so plainly,
    // save nothing, and keep the skill context it did have. It must NOT invent a storefront.
    assert!(coder_res.artifacts.is_empty(), "a desk with no model saved files anyway");
    assert!(coder_res.reply.contains("Not run yet"));
    assert!(coder_res.reply.contains("Build modular JS shop state"));
    assert!(!coder_res.reply.contains("```"));
    assert!(!coder_res.reply.contains("Mini Shop"));

    let ui_res = orchestrator::handle_local_agent_gateway(
        &storage,
        LocalAgentGatewayRequest {
            agent_id: "ui_builder".into(),
            chat_id: chat.id.clone(),
            run_id: Some(proposal.id.clone()),
            phase: "layout_tokens+dom_merge".into(),
            task: "Build merged HTML shop UI".into(),
            skill_ids: vec![skill.id.clone()],
        },
    )
    .await
    .expect("ui_builder gateway call");
    // The unanswered coder step is not stored as that agent's output, so there is no
    // fabricated "prior output" for the next agent to merge with.
    assert!(ui_res.artifacts.is_empty());
    assert!(ui_res.reply.contains("Not run yet"));

    let html_ui = ui::index();
    // The page names itself the way it is branded, not in the orchestrator's shouty author label.
    assert!(html_ui.contains("<title>mosh-desk — Your AI workspace</title>"));
    assert!(html_ui.contains("aria-label=\"mosh-desk home\""));
    // The run surface: an answer, its files, and a preview panel beside the conversation.
    assert!(html_ui.contains("function renderRun"));
    assert!(html_ui.contains("id=\"preview-panel\""));
    assert!(!html_ui.contains("renderOrchestrationCard"));

    let _ = tokio::fs::remove_dir_all(&tmp).await;
}
