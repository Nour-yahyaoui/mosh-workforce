//! Ask the builder again when the page it returned is not finished.
//!
//! [`crate::page_quality`] reads an answer and names what is missing; this is the one place that is
//! allowed to spend a second request on that verdict. It is separate from
//! [`crate::orchestrator`] because it is a loop over a future, which is awkward to test, while the
//! decision (`is a retry worth it?`) is a plain function and is tested without a network.
//!
//! The bounds, in the order they matter:
//!
//! - **Once.** A second repair costs a second call to a model that already ignored the prompt's
//!   own quality rules. Twice is a loop, and a loop on a bad page is how a run turns a one-minute
//!   task into a five-minute one with the same ugly result.
//! - **Pages only.** [`agent_builds_pages`] keeps this off the analyst, the reviewer and the
//!   researcher, whose answers have no `<title>` and never should. A critique aimed at prose is
//!   noise that arrives with an authoritative tone.
//! - **The first answer is the fallback.** If the retry fails, times out, or comes back worse, the
//!   run keeps the first page. Improvement is attempted, never required, so the retry can only
//!   change the outcome, not break the run.

use std::future::Future;

use crate::page_quality::inspect_page;

/// The agents whose output is a page someone will look at.
///
/// This is the roster's own distinction — the ones that emit HTML — not a guess about who
/// writes code: `coder` returns a diff as often as a page, and a diff has no sections to check.
pub fn agent_builds_pages(agent_id: &str) -> bool {
    matches!(agent_id, "ui_builder" | "ui-designer" | "frontend")
}

/// Why a second request was made, or that it was not. Recorded in the run log so a person can see
/// the retry happened without reading the model's answer twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Retry {
    /// The page was unfinished; the list of defects is in the answer the model was sent.
    Asked,
    /// The page passed, or was not a page.
    NotNeeded,
    /// Not a page-building agent.
    NotAPageAgent,
}

/// Ask, inspect, and ask once more if the page came back unfinished.
///
/// `ask` is called with the original task on the first attempt and with `task + critique` on the
/// second, so the retry is the same request plus one paragraph naming the defect. Taking the ask as
/// a closure is what makes the whole thing testable: the tests below answer from a `Vec` instead of
/// a model.
///
/// The returned answer is the retry's only when it is a page and the first one was not finished.
/// A retry that returns prose, an error, or an equally bare page leaves the first answer in place.
pub async fn with_retry<F, Fut>(agent_id: &str, task: &str, ask: F) -> (String, Retry)
where
    F: Fn(String) -> Fut,
    Fut: Future<Output = Option<String>>,
{
    let Some(first) = ask(task.to_string()).await else {
        // Nothing answered. The caller already knows how to say that; a retry against a provider
        // that is not there would only double the wait before the same sentence.
        return (String::new(), Retry::NotNeeded);
    };
    if !agent_builds_pages(agent_id) {
        return (first, Retry::NotAPageAgent);
    }
    let defects = inspect_page(&first);
    if defects.is_empty() {
        return (first, Retry::NotNeeded);
    }
    let critique = defects.critique();
    let second = ask(format!("{task}\n\n{critique}")).await;
    match second {
        Some(second) if inspect_page(&second).items.len() < defects.items.len() => {
            (second, Retry::Asked)
        }
        // Worse, equal, or silent: keep the page we have rather than swap a bad page for one the
        // checks like less.
        _ => (first, Retry::Asked),
    }
}

/// Ask one agent for its answer, retrying a page builder once.
///
/// This is the form [`crate::orchestrator`] calls, and it is here rather than there because the
/// orchestrator module is at its size ceiling. `Err` keeps the meaning it has at the call site: no
/// model answered, and there is nothing to report as work.
pub(crate) async fn call_agent(
    storage: &crate::storage::DeskStorage,
    manifest: &crate::models::AgentManifest,
    task: &str,
    ctx: &str,
) -> Result<String, crate::offline::Reason> {
    let (answer, retry) = with_retry(&manifest.id, task, |prompt| {
        // The manifest is cloned into the attempt because the second attempt is a second future,
        // and a future may not borrow the frame the first one borrowed.
        let manifest = manifest.clone();
        async move {
            let brain = &manifest.brain_id;
            crate::orchestrator::call_mosh_brain_for_agent(storage, brain, &prompt, ctx)
                .await
                .ok()
        }
    })
    .await;
    match retry {
        Retry::Asked => {
            storage
                .record_activity(
                    "gateway.agents.retried",
                    &manifest.id,
                    "page came back unfinished; asked once more with the defect named",
                )
                .await;
            Ok(answer)
        }
        // Nothing answered. An empty answer is how `with_retry` says so.
        _ if answer.trim().is_empty() => Err(crate::offline::Reason::NoModel),
        _ => Ok(answer),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    const GOOD: &str = "```html\n<!doctype html><html><head><title>Shop</title>\
        <meta name=\"viewport\" content=\"width=device-width\">\
        <style>:root{--ink:#111}</style></head><body>\
        <header>head</header><main><section>one</section><section>two</section></main>\
        <footer>foot</footer></body></html>\n```";

    const BARE: &str = "```html\n<div><h1>Olive oil</h1><p>Best in Sfax</p></div>\n```";

    /// Answer with a queue of replies, and record the prompts that were asked.
    fn scripted<'a>(
        replies: Vec<Option<&'a str>>,
        seen: &'a RefCell<Vec<String>>,
    ) -> impl Fn(String) -> std::future::Ready<Option<String>> + 'a {
        let replies = RefCell::new(replies.into_iter());
        move |prompt: String| {
            seen.borrow_mut().push(prompt);
            let next = replies.borrow_mut().next().flatten().map(|s| s.to_string());
            std::future::ready(next)
        }
    }

    #[tokio::test]
    async fn a_finished_page_costs_one_request() {
        let seen = RefCell::new(Vec::new());
        let ask = scripted(vec![Some(GOOD)], &seen);
        let (answer, retry) = with_retry("ui_builder", "build a shop page", ask).await;
        assert_eq!(retry, Retry::NotNeeded);
        assert_eq!(answer, GOOD);
        assert_eq!(seen.borrow().len(), 1);
    }

    #[tokio::test]
    async fn an_unfinished_page_is_asked_for_once_more_and_the_prompt_names_the_defect() {
        let seen = RefCell::new(Vec::new());
        let ask = scripted(vec![Some(BARE), Some(GOOD)], &seen);
        let (answer, retry) = with_retry("ui_builder", "build a shop page", ask).await;
        assert_eq!(retry, Retry::Asked);
        assert_eq!(answer, GOOD, "the better page wins");
        let prompts = seen.borrow();
        assert_eq!(prompts.len(), 2, "exactly one retry");
        assert_eq!(prompts[0], "build a shop page");
        assert!(prompts[1].starts_with("build a shop page"));
        assert!(prompts[1].contains("no <title>"), "{}", prompts[1]);
    }

    #[tokio::test]
    async fn a_retry_that_is_no_better_leaves_the_first_answer_in_place() {
        let seen = RefCell::new(Vec::new());
        let ask = scripted(vec![Some(BARE), Some(BARE)], &seen);
        let (answer, retry) = with_retry("ui_builder", "build a page", ask).await;
        assert_eq!(retry, Retry::Asked);
        assert_eq!(answer, BARE);
        assert_eq!(seen.borrow().len(), 2);
    }

    #[tokio::test]
    async fn a_retry_that_fails_does_not_lose_the_first_page() {
        let seen = RefCell::new(Vec::new());
        let ask = scripted(vec![Some(BARE), None], &seen);
        let (answer, _) = with_retry("ui_builder", "build a page", ask).await;
        assert_eq!(answer, BARE);
    }

    #[tokio::test]
    async fn non_page_agents_are_never_retried() {
        for agent in ["analyst", "coder", "reviewer", "researcher"] {
            let seen = RefCell::new(Vec::new());
            let ask = scripted(vec![Some(BARE), Some(GOOD)], &seen);
            let (answer, retry) = with_retry(agent, "analyse this", ask).await;
            assert_eq!(retry, Retry::NotAPageAgent, "{agent}");
            assert_eq!(answer, BARE);
            assert_eq!(seen.borrow().len(), 1, "{agent} was asked twice");
        }
    }

    #[tokio::test]
    async fn nothing_answered_is_not_retried() {
        let seen = RefCell::new(Vec::new());
        let ask = scripted(vec![None], &seen);
        let (answer, _) = with_retry("ui_builder", "build a page", ask).await;
        assert!(answer.is_empty());
        assert_eq!(seen.borrow().len(), 1);
    }
}
