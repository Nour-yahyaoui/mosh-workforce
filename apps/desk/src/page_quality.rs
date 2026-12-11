//! Did the page that came back actually look like a page?
//!
//! A model that returns 3 KB of HTML, no `<title>` and three unnamed sections has not built a
//! landing page, and shipping it to a person costs them the time it takes to decide it is bad. The
//! cheap response is a stricter prompt, which this repository already has and which the model
//! already ignored. The honest response is to read the answer once, name the specific defect, and
//! ask again — the same shape as the malformed-arguments repair in `mosh-llm`.
//!
//! Two rules keep this from becoming a model grading its own homework:
//!
//! 1. **The checks are structural, not aesthetic.** A `<title>`, a named stylesheet or an inline
//!    `<style>`, more than one section-level element, a viewport meta. Nothing here judges taste,
//!    because a proxy for taste that is wrong sends a good page back to be made worse.
//! 2. **One retry.** A second round costs a second request, and a model that failed every
//!    structural check twice is not one more sentence away from success.
//!
//! What the critique deliberately does *not* do is report a page as broken because it is 3 KB. A
//! tight, well-made page can be small; the report says what is *absent*, and the model decides
//! what to add.

/// What a page is missing, in the words the model is shown.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Defects {
    pub items: Vec<&'static str>,
}

impl Defects {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The instruction a retry adds. Empty when there is nothing to fix, so the caller can use
    /// the presence of a critique as the decision to retry.
    pub fn critique(&self) -> String {
        if self.items.is_empty() {
            return String::new();
        }
        let list = self
            .items
            .iter()
            .map(|item| format!("- {item}"))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "The page you returned is not finished enough to hand over. Specifically:\n{list}\n\n\
             Return the whole page again, complete, with each of those addressed. Keep what \
             already worked, and do not explain the change."
        )
    }
}

/// Check the largest HTML block in an answer.
///
/// Returns `Defects` with an empty list for a page that passes, and for an answer with no page at
/// all — a chat reply quoting one HTML snippet is not a deliverable, and "you did not build a
/// page" is not a defect the model can act on.
pub fn inspect_page(answer: &str) -> Defects {
    let Some(page) = largest_html(answer) else {
        return Defects { items: Vec::new() };
    };
    let lower = page.to_ascii_lowercase();
    let mut items = Vec::new();

    // A page with no title is a page with no name and no browser-tab label. It is also the single
    // strongest signal that the model wrote a fragment and called it a document.
    if !lower.contains("<title") {
        items.push("no <title> element, so the page has no name");
    }
    if !lower.contains("viewport") {
        items.push("no viewport meta tag, so it will not lay out on a phone");
    }
    // Styling: inline styles are the expected shape for a single-file page, so either counts.
    if !lower.contains("<style") && !lower.contains("stylesheet") {
        items.push("no styles at all: neither a <style> element nor a linked stylesheet");
    }
    // Structure. One `<div>` holding a heading is a placeholder; a page has sections.
    let sections = lower.matches("<section").count()
        + lower.matches("<header").count()
        + lower.matches("<footer").count()
        + lower.matches("<main").count()
        + lower.matches("<nav").count();
    if sections < 3 {
        items.push("fewer than three structural sections (header, main, footer, nav, section)");
    }
    // A page of Lorem ipsum is not finished by anyone's standard.
    if lower.contains("lorem ipsum") {
        items.push("placeholder text (lorem ipsum) instead of real copy");
    }
    Defects { items }
}

/// The longest ```html block, or `None` when the answer has none.
///
/// Longest rather than first: a model that writes a short example and then the real page should be
/// judged on the real page.
fn largest_html(answer: &str) -> Option<&str> {
    let mut best: Option<&str> = None;
    let mut rest = answer;
    while let Some(start) = rest.find("```") {
        let after = &rest[start + 3..];
        let tag_end = after.find('\n')?;
        let tag = after[..tag_end].trim().to_ascii_lowercase();
        let body = &after[tag_end + 1..];
        let Some(close) = body.find("```") else {
            // An unterminated fence is a stream that stopped; the content is still the answer.
            let is_html = tag.starts_with("html") || tag.starts_with("htm");
            if is_html && best.map(|b| body.len() > b.len()).unwrap_or(true) {
                best = Some(body);
            }
            break;
        };
        if tag.starts_with("html") || tag.starts_with("htm") {
            let content = &body[..close];
            if best.map(|b| content.len() > b.len()).unwrap_or(true) {
                best = Some(content);
            }
        }
        rest = &body[close + 3..];
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "```html\n<!doctype html><html><head><title>Shop</title>\
        <meta name=\"viewport\" content=\"width=device-width\">\
        <style>:root{--ink:#111}</style></head><body>\
        <header>head</header><main><section>one</section><section>two</section></main>\
        <footer>foot</footer></body></html>\n```";

    #[test]
    fn a_finished_page_has_nothing_to_fix() {
        let defects = inspect_page(GOOD);
        assert!(defects.is_empty(), "{:?}", defects.items);
        assert!(defects.critique().is_empty());
    }

    /// The reported page: a fragment with styles but no title, no viewport and no sections —
    /// which is exactly what "too basic" looked like from the outside.
    #[test]
    fn the_bare_page_from_the_report_is_every_defect_at_once() {
        let bare = "```html\n<div><h1>Zitouni Olive Oil</h1><p>Best oil in Sfax</p></div>\n```";
        let defects = inspect_page(bare);
        assert_eq!(defects.items.len(), 4, "{:?}", defects.items);
        let critique = defects.critique();
        assert!(critique.contains("no <title>"));
        assert!(critique.contains("viewport"));
        assert!(critique.contains("no styles"));
        assert!(critique.contains("structural sections"));
        assert!(critique.contains("Return the whole page again"), "{critique}");
    }

    #[test]
    fn placeholder_copy_is_a_defect_on_its_own() {
        // Only the header's text node, so the structure still counts as finished.
        let page = GOOD.replace(">head<", ">Lorem ipsum dolor<");
        assert!(inspect_page(&page).items.iter().any(|item| item.contains("lorem ipsum")));
    }

    #[test]
    fn an_answer_without_a_page_is_not_a_defect_because_it_is_not_a_page() {
        assert!(inspect_page("Here is a sentence about nothing.").is_empty());
        assert!(inspect_page("```rust\nfn main() {}\n```").is_empty());
    }

    #[test]
    fn the_longest_html_block_is_the_one_judged() {
        let answer = format!(
            "```html\n<p>a small example</p>\n```\n\n{}",
            GOOD.replace("Shop", "The real page")
        );
        let defects = inspect_page(&answer);
        assert!(defects.is_empty(), "the real page passes: {:?}", defects.items);
    }

    #[test]
    fn an_unterminated_fence_is_still_read() {
        let broken = "```html\n<!doctype html><html><body><main>hi</main>";
        assert!(!inspect_page(broken).is_empty(), "a cut-off page is still judged");
    }
}
