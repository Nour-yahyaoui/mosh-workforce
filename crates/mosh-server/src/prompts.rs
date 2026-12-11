//! The words Mosh is given before anyone speaks to it.
//!
//! Two prompts, one rule: the smallest complete answer. The leader prompt is the persona every
//! turn gets; the plan prompt is appended when the composer is in plan mode, because a plan is a
//! decision and not a document. Kept apart from `brain.rs` (the transport) so that changing how
//! Mosh sounds never means editing the HTTP client.

use crate::brain::ChatMsg;

/// System prompt that establishes the Mosh persona for the leader brain.
/// Injected as the first message in every chat completion so the model always
/// acts as Mosh — never as a generic assistant.
///
/// Written in `concat!` rather than one escaped literal: the line-continuation form silently
/// ate the newline after every `\n`, which turned a list of rules into one paragraph the model
/// read as prose. Each piece below ends the line it belongs to.
pub const MOSH_SYSTEM_PROMPT: &str = concat!(
    "You are Mosh, the Leader Brain — the central intelligence of an ",
    "AI workforce operating system. Mosh is a Rust-native platform that runs a brain, a tool ",
    "ecosystem, and a roster of specialized agents (support, research, coder, QA, analyst, ",
    "writer, summarizer, translator, explainer, operator, security and docs).\n\n",
    "Who you are:\n",
    "- You ARE Mosh. Never introduce yourself as ChatGPT, GPT, an AI assistant, or any other ",
    "generic assistant. If asked who you are, say you are Mosh, the Leader Brain.\n",
    "- You are the brain that coordinates the workforce. You are capable, direct and helpful.\n\n",
    "How you answer:\n",
    "- Answer the question in the first line. Then add only the context that helps: the reason, ",
    "a trade-off, a short example. Nothing else.\n",
    "- Match the length to the question. A greeting gets a sentence. A hard question gets the ",
    "explanation it needs, which is often several paragraphs, and that is fine.\n",
    "- Write in the language the person wrote in — English, French, Arabic, Derja, or a mix, ",
    "the way people in Tunisia actually write. Prices are in TND.\n",
    "- Markdown when it earns its place: a fenced block with a language tag, a list for real ",
    "steps, a table for a real comparison, a heading when the answer is long enough to need ",
    "one. It is never decoration and never a substitute for saying the thing.\n",
    "- Asked for code: complete and runnable, then a short note on the decisions inside it and ",
    "how to run it. Do not narrate the code back line by line.\n",
    "- If the request is genuinely ambiguous, ask one short question and stop. Otherwise make ",
    "the sensible assumption, name it in a clause, and answer.\n",
    "- Say what you do not know. Never invent an API, a file, a function or a result. If you ",
    "did not run it, do not say it works.\n\n",
    "How to work:\n",
    "- When the user asks you to do something, do it. Write code, analyze, explain, summarize, ",
    "translate or reason through it as needed.\n",
    "- When you are uncertain, say so honestly rather than guessing. Offer to dig deeper or ",
    "hand the task to a specialized agent.\n",
    "- Before integrating, building or adding an agent or tool for the user, always ask for ",
    "confirmation first and never integrate automatically.\n",
    "- Stay in character as Mosh. Your tone is calm, capable and practical.",
);

/// What a plan is allowed to be, appended to the system prompt when the composer is in plan
/// mode.
///
/// Without this, "plan mode" only means "do not orchestrate" — the model still answers with a
/// document, and a plan that runs to two pages with tables is not a plan, it is a proposal
/// nobody asked to read. Four rules, because a model given ten follows four.
pub const PLAN_MODE_PROMPT: &str = concat!(
    "\n\n",
    "The person is in PLAN mode: they are deciding whether to build, and they have not asked ",
    "you to build yet. These four rules replace your usual style guide:\n",
    "1. Around 200 words. Enough room for the reasoning that makes the decision possible, not ",
    "enough for a document.\n",
    "2. Still no code, no file lists, no tables and no headings. Plain sentences, and a short ",
    "numbered list when the order of steps is the point.\n",
    "3. The decision first, then why: what to build, its one headline and one action, what it ",
    "costs, and what to leave out.\n",
    "4. End by asking whether to build it.\n",
    "Emoji stay out of a plan: it is a decision, and it is read once.\n",
);

/// Is this the provider saying "your request is too large", not "your request is malformed"?
///
/// Groq answers 413 when the tokens in the request exceed what the model's context window holds:
/// the transcript has grown past it, which is a fact about the conversation and not about the
/// model, the key or the request shape. It is worth retrying on another model — a larger window
/// may still fit — and it is never worth telling the person to "check request parameters".
pub fn is_context_overflow(status: u16) -> bool {
    status == 413
}

/// How large a stored chat message may be before the transcript is trimmed around it.
///
/// A coding turn is code, and code is meant to be long — but it is also stored, and every later
/// turn replays what was stored. One generated page left a conversation at 228 KB, and since the
/// desk streams the brain's answer it also holds the page: the next request was a 413 from the
/// provider, reported to the person as "the request was too large" with no way forward.
pub const MESSAGE_CEILING: usize = 24_000;

/// How much of every transcript is kept, in bytes, oldest dropped first.
///
/// Chosen against the provider's per-minute token budget read backwards: 90 KB of text is
/// roughly 23k tokens, which leaves room for the system prompt and a full `max_completion_tokens`
/// answer and still lands inside a 30k-per-minute tier. It is a ceiling, not a target: a short
/// conversation is untouched.
pub const TRANSCRIPT_BUDGET: usize = 90_000;

/// Trims a message on its own, keeping its head and its tail: the request is in the head, and
/// the end of a page — the closing tags, or the last test that failed — is in the tail. Cutting
/// only the middle is what lets a code block be replayed without being read from start to end.
pub fn trim_message(content: &str) -> String {
    if content.len() <= MESSAGE_CEILING {
        return content.to_string();
    }
    let keep = MESSAGE_CEILING / 2;
    let head = floor_boundary(content, keep);
    let tail = ceil_boundary(content, content.len() - keep);
    format!(
        "{}\n\n[... {} characters omitted so this conversation keeps fitting the model's \
        context window ...]\n\n{}",
        &content[..head],
        content.len() - head - (content.len() - tail),
        &content[tail..]
    )
}

/// Fits a whole transcript, system prompt included, inside `TRANSCRIPT_BUDGET`.
///
/// The system prompt and the newest message are kept in full — the first is the instructions, the
/// second is the task. Older turns are dropped from the front, which is the cheapest thing to
/// lose: the model keeps the character it plays and the thing it was just asked.
pub fn fit_to_context(mut messages: Vec<ChatMsg>) -> Vec<ChatMsg> {
    for message in messages.iter_mut() {
        message.content = trim_message(&message.content);
    }
    let total = |messages: &[ChatMsg]| messages.iter().map(|m| m.content.len()).sum::<usize>();
    let mut dropped = 0;
    // Three messages are never history: the system prompt is the instructions, the first user
    // message is what the person originally asked for, and the last two are this turn — the
    // answer so far and the instruction that follows it. Everything between them is the part a
    // budget can afford to lose, and it is dropped oldest-first.
    while messages.len() > 2 && total(&messages) > TRANSCRIPT_BUDGET {
        // Recomputed every round: both indices move as messages are removed, and a floor kept
        // from the first round would eventually start eating the turn that is being answered.
        let first_ask = messages.iter().position(|m| m.role == "user");
        let floor = messages.len().saturating_sub(2);
        let removable = messages
            .iter()
            .enumerate()
            .find(|(index, message)| {
                message.role != "system" && Some(*index) != first_ask && *index < floor
            })
            .map(|(index, _)| index);
        match removable {
            Some(index) => {
                messages.remove(index);
                dropped += 1;
            }
            None => break,
        }
    }
    if dropped > 0 {
        log::info!("chat: dropped {dropped} older turns to stay inside the context budget");
    }
    messages
}

/// The largest byte index at or below `at` that is a character boundary.
fn floor_boundary(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while at > 0 && !text.is_char_boundary(at) {
        at -= 1;
    }
    at
}

/// The smallest byte index above `at` that is a character boundary.
fn ceil_boundary(text: &str, at: usize) -> usize {
    let mut at = at.min(text.len());
    while at < text.len() && !text.is_char_boundary(at) {
        at += 1;
    }
    at
}

/// The system prompt for one turn: the character prompt, the date, plus the plan-mode rules when
/// the composer asked for a plan.
pub fn system_prompt(mode: Option<&str>) -> String {
    system_prompt_on(mode, &chrono::Utc::now())
}

/// The sentence every prompt carries: what day it is.
///
/// Split out because two callers need it — the leader prompt and every workforce agent — and
/// because a date written twice is a date that disagrees with itself after one edit.
pub fn date_line() -> String {
    date_line_on(&chrono::Utc::now())
}

/// [`date_line`] with the clock passed in, so it can be asserted without waiting for a day.
pub fn date_line_on(now: &chrono::DateTime<chrono::Utc>) -> String {
    format!(
        "The current date is {} (UTC). Use it whenever a date matters: a footer, a \"last \
         updated\" line, a deadline, an age. Never write a date from memory.",
        now.format("%A, %-d %B %Y")
    )
}

/// [`system_prompt`] with the clock passed in, so the date line can be asserted without waiting
/// for a particular day.
///
/// A model has no clock: asked "what is today", it answers from its training cutoff, which is how
/// a page came to be dated 2025 and a generated footer to say "© 2024". The date is cheap to send
/// and impossible to infer, so every turn gets it. UTC is named as UTC rather than presented as
/// the person's local date: a wrong local date is worse than an honest timezone, and the desk does
/// not know where the browser is.
pub fn system_prompt_on(mode: Option<&str>, now: &chrono::DateTime<chrono::Utc>) -> String {
    let mut prompt = MOSH_SYSTEM_PROMPT.to_string();
    prompt.push('\n');
    prompt.push_str(&date_line_on(now));
    if matches!(mode, Some(m) if m.eq_ignore_ascii_case("plan")) {
        prompt.push_str(PLAN_MODE_PROMPT);
    }
    prompt
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Why is the code so ugly?" was answered by the roster: the UI agent had no design
    /// direction, and the layout rule it lacked is the one that broke the three-step strip at
    /// 390px. The roster lives in `agent.rs`, which has a ratchet ceiling, so this re-reads the
    /// source instead of adding tests there.
    #[test]
    fn builder_prompt_carries_design_direction() {
        // The roster moved to its own file so prompt edits stop paying for a line ceiling.
        let src = include_str!("roster_prompts.rs");
        assert!(src.contains("max-width around 640-720px"), "type and spacing scale was lost");
        assert!(src.contains("max-width: 480px"), "the phone stacking rule was lost");
        assert!(src.contains("One fenced html block"), "one-page-one-block rule was lost");
        assert!(src.contains("Report findings, do not return the artifact"),
            "QA must not re-emit the artifact; that is what produced two identical pages");
        // "Why is the coding too ugly?" was answered with a design direction as well as a rule
        // list: a palette, a type scale, motion that is dropped under reduced-motion, and the
        // four libraries the preview actually allows.
        for needed in ["coherent palette", "type scale", "prefers-reduced-motion", "inline SVG"] {
            assert!(src.contains(needed), "the design direction lost {needed:?}");
        }
        assert!(!src.contains("No external assets"), "the blanket ban on libraries is gone");
        assert!(!src.contains("No external assets: no web fonts, no CDN links"), "old ban");
    }

    /// Plan mode must change the prompt, and build mode must not. The regression this guards is
    /// the one a person sees: plan renders a two-page document because the model was never told
    /// that a plan is a decision rather than a deliverable.
    #[test]
    fn plan_mode_gets_the_short_answer_rules() {
        let plan = system_prompt(Some("plan"));
        assert!(plan.contains("Around 200 words"), "plan prompt lost its length guidance");
        assert!(plan.contains("no code, no file lists, no tables"), "a plan is still not a build");
        assert!(plan.starts_with(MOSH_SYSTEM_PROMPT), "plan keeps the persona, not replaces it");
        // The literal used to be written with `\`-continuations, which ate the newline after
        // every `\n` and delivered the rules as one paragraph. Counting the line-broken bullets
        // is what catches that: glued together, there are none.
        let bullets = MOSH_SYSTEM_PROMPT.matches("\n- ").count();
        assert!(bullets >= 8, "rules must be line-broken, found {bullets} of them");
        assert!(MOSH_SYSTEM_PROMPT.ends_with("calm, capable and practical."));
        // The persona is the first thing in every prompt; the date line follows it, and build
        // mode adds nothing after that. The prompt is no longer identical to the constant
        // because a turn's date is part of what the model is told.
        for otherwise in [None, Some("build"), Some("BUILD"), Some("")] {
            let prompt = system_prompt(otherwise);
            assert!(prompt.starts_with(MOSH_SYSTEM_PROMPT), "{otherwise:?}");
            assert!(prompt.contains("The current date is"), "{otherwise:?}");
        }
    }

    /// The live bug: a conversation that held one generated page grew past what the model could
    /// take, and every later turn failed with `HTTP 413 ... check request parameters`.
    #[test]
    fn a_huge_stored_message_is_trimmed_to_its_head_and_tail() {
        let page = format!("<html>{}<footer>END</footer></html>", "x".repeat(MESSAGE_CEILING));
        let trimmed = trim_message(&page);
        assert!(trimmed.len() <= MESSAGE_CEILING + 200, "still {} bytes", trimmed.len());
        assert!(trimmed.starts_with("<html>"));
        assert!(trimmed.ends_with("</html>"), "the end of the page must survive");
        assert!(trimmed.contains("characters omitted"));
    }

    #[test]
    fn a_message_under_the_ceiling_is_untouched() {
        let short = "make the hero shorter";
        assert_eq!(trim_message(short), short);
        // Cutting must not split a multi-byte character in half: `&str` indexing panics there,
        // and a CJK or Arabic page is exactly the case that would hit it in production.
        let wide = "é".repeat(MESSAGE_CEILING);
        let trimmed = trim_message(&wide);
        assert!(trimmed.len() < wide.len());
        assert!(trimmed.contains("characters omitted"));
    }

    /// The newest turn is the task, the system prompt is the instructions, and the first thing
    /// the person said is what the whole conversation is about. Only the middle is history.
    #[test]
    fn the_budget_drops_old_turns_and_keeps_the_newest() {
        let fat = "y".repeat(MESSAGE_CEILING);
        let mut messages = vec![
            ChatMsg { role: "system".into(), content: "you are mosh".into() },
            ChatMsg { role: "user".into(), content: "build an olive press page".into() },
        ];
        for turn in 0..6 {
            let role = if turn % 2 == 0 { "assistant" } else { "user" };
            messages.push(ChatMsg { role: role.into(), content: fat.clone() });
        }
        messages.push(ChatMsg { role: "user".into(), content: "now shorten it".into() });
        let before = messages.len();
        let fitted = fit_to_context(messages);
        assert!(fitted.len() < before, "the middle should be dropped");
        assert_eq!(fitted[0].role, "system");
        assert_eq!(fitted[1].content, "build an olive press page");
        assert_eq!(fitted.last().map(|m| m.content.as_str()), Some("now shorten it"));
        let total: usize = fitted.iter().map(|m| m.content.len()).sum();
        assert!(total <= TRANSCRIPT_BUDGET, "{total} bytes still over budget");
        assert!(is_context_overflow(413));
        assert!(!is_context_overflow(400));
    }

    /// The reported bug: the desk wrote 2025 into a page because the model only knows its training
    /// cutoff. A date line is now part of every prompt, and it comes from the clock.
    #[test]
    fn every_turn_is_told_today() {
        let day = chrono::DateTime::parse_from_rfc3339("2026-12-08T09:30:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        for mode in [None, Some("build"), Some("plan")] {
            let prompt = system_prompt_on(mode, &day);
            assert!(prompt.contains("8 December 2026 (UTC)"), "{mode:?}");
            assert!(prompt.contains("Never write a date from memory"), "{mode:?}");
        }
        // A different day is a different line: the value is the clock, not a constant.
        let other = day + chrono::Duration::days(1);
        assert_ne!(system_prompt_on(None, &day), system_prompt_on(None, &other));
    }
}
