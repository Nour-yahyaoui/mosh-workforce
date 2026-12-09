//! What an agent says when no model answered.
//!
//! This used to be the opposite. Every desk without Groq keys returned a hardcoded
//! "Mosh Mini Shop" storefront, in three pieces, written to look like the agents had done the
//! work. Ask for a pricing page and you got a shop. Ask in French and you got English demo
//! products. Ask anything at all and the run "saved" the same four fake products as real files.
//!
//! A fallback can be short. It cannot be fiction. What it may say is what is actually true: the
//! task, the skills that were ready, and the one thing that is missing. Nothing else.

/// Why no model produced an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    /// The brain answered, but returned nothing usable — usually no provider key on its side.
    NoModel,
    /// The brain could not be reached, or did not answer before the client's 45s timeout.
    /// A timeout is not distinguished from a refused connection on purpose: both mean the same
    /// thing to the person waiting, and a variant nothing can produce is a lie.
    Unreachable,
}

impl Reason {
    fn sentence(self) -> &'static str {
        match self {
            Reason::NoModel => {
                "The planning model returned nothing. Its provider key is most likely missing."
            }
            Reason::Unreachable => "Mosh could not reach the brain service.",
        }
    }
}

/// A short, true statement of why this turn produced no work.
///
/// The task is echoed back so the user can see it was received and can send it again without
/// retyping. It is trimmed to a readable line rather than dumped whole.
pub fn report(task: &str, skills: &[String], reason: Reason) -> String {
    let asked = echo_task(task);

    let mut out = String::from("## Not run yet\n\n");
    out.push_str(&format!("**{asked}** needs a language model, and none answered.\n\n"));
    out.push_str(reason.sentence());
    out.push_str("\n\n");

    if !skills.is_empty() {
        let names: Vec<&str> = skills.iter().map(|s| s.as_str()).take(6).collect();
        out.push_str(&format!("Skills were ready: {}\n\n", names.join(", ")));
    }

    out.push_str(
        "Nothing was written to the workspace, so there is nothing to undo. \
         Add a provider key under Settings, then send this again — what you typed is still here.",
    );
    out
}

/// The task as it should appear back to the person: trimmed, and cut at a word boundary.
pub fn echo_task(task: &str) -> String {
    let asked = task.trim();
    if asked.is_empty() {
        "this request".to_string()
    } else {
        truncate_chars(asked, 160)
    }
}

/// Cut to at most `max` characters on a word boundary, and say so with an ellipsis.
fn truncate_chars(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut cut: String = s.chars().take(max).collect();
    if let Some(idx) = cut.rfind(' ') {
        if idx > max / 2 {
            cut.truncate(idx);
        }
    }
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skills() -> Vec<String> {
        vec!["glass.brand".to_string(), "mosh.shop-ui".to_string()]
    }

    #[test]
    fn says_what_was_asked() {
        let out = report("build me a pricing page", &skills(), Reason::NoModel);
        assert!(out.contains("build me a pricing page"));
    }

    #[test]
    fn names_the_reason() {
        let a = report("x", &[], Reason::NoModel);
        let b = report("x", &[], Reason::Unreachable);
        assert!(a.contains("provider key"));
        assert!(b.contains("could not reach"));
        assert_ne!(a, b);
    }

    #[test]
    fn lists_the_skills_that_were_ready() {
        let out = report("x", &skills(), Reason::NoModel);
        assert!(out.contains("glass.brand"));
        assert!(out.contains("mosh.shop-ui"));
    }

    #[test]
    fn omits_the_skill_line_when_there_are_none() {
        let out = report("x", &[], Reason::NoModel);
        assert!(!out.contains("Skills were ready"));
    }

    #[test]
    fn promises_nothing_was_written() {
        let out = report("x", &[], Reason::NoModel);
        assert!(out.contains("Nothing was written"));
        assert!(out.contains("Settings"));
    }

    #[test]
    fn survives_an_empty_task() {
        let out = report("   ", &[], Reason::NoModel);
        assert!(out.contains("this request"));
        assert!(!out.contains("**\u{200b}"));
    }

    #[test]
    fn trims_a_long_task_on_a_word_boundary() {
        // The echo of what was asked is the thing that gets cut, not the sentence around it.
        // Measuring the whole line measured the sentence's own length and could never pass.
        let task = "please ".repeat(60);
        let echoed = echo_task(&task);
        assert!(echoed.chars().count() < 200, "echo was {} chars", echoed.chars().count());
        assert!(echoed.ends_with('…'), "a cut must say it was cut: {echoed}");
        // A cut lands between words, never inside one.
        assert!(!echoed.trim_end_matches('…').ends_with("pleas"), "cut mid-word: {echoed}");
        // And the sentence that carries it is still whole.
        let out = report(&task, &[], Reason::NoModel);
        assert!(out.contains(&echoed));
    }

    #[test]
    fn invents_no_storefront() {
        // The regression this module exists for: the old fallback shipped a shop with prices to
        // anyone who asked for anything.
        let out = report("write a haiku about rain", &skills(), Reason::NoModel);
        for forbidden in ["Mini Shop", "Keycap", "cart", "PRODUCTS", "price: 49", "USD", "$"] {
            assert!(!out.contains(forbidden), "offline report leaked {forbidden}: {out}");
        }
    }

    #[test]
    fn emits_no_code_fence_so_no_artifact_is_saved() {
        let out = report("build a landing page", &skills(), Reason::NoModel);
        assert!(!out.contains("```"), "an offline report must not produce files");
    }
}
