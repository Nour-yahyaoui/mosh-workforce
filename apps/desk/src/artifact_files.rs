//! Fenced blocks in an answer, turned into named files.
//!
//! Naming is where an answer stops being text and becomes something a person can open, so the
//! rules live here on their own: [`Kind`] decides which fences are deliverables, and
//! [`from_answer`] decides what each one is called.

use std::collections::{HashMap, HashSet};

use crate::naming::{declared_name, positional, title_name, unique};

/// The kinds of block worth writing to a file. A ```` ```rust ```` block in a chat answer is
/// usually an illustration, not a deliverable, and is left in the conversation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Html,
    Js,
    Css,
    Json,
    Other,
}

impl Kind {
    /// The fence tags that produce a file, and the extension each one becomes.
    pub fn from_fence(tag: &str) -> Option<(Self, &'static str)> {
        match tag.trim().to_ascii_lowercase().as_str() {
            "html" | "htm" | "xhtml" => Some((Self::Html, "html")),
            "javascript" | "js" | "mjs" | "jsx" | "ts" | "typescript" | "tsx" => {
                Some((Self::Js, "js"))
            }
            "css" => Some((Self::Css, "css")),
            "json" => Some((Self::Json, "json")),
            "svg" => Some((Self::Other, "svg")),
            "md" | "markdown" => Some((Self::Other, "md")),
            "txt" | "text" => Some((Self::Other, "txt")),
            _ => None,
        }
    }

    /// Only a page can be previewed in a browser.
    pub fn is_page(self) -> bool {
        self == Self::Html
    }
}

/// One file a run produced, before it is written anywhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Produced {
    /// The file name, already slugged and already unique within this set.
    pub name: String,
    /// The extension, for the UI's icon and preview decision.
    pub lang: String,
    pub content: String,
}

/// Read the code blocks out of one answer and name them.
///
/// There is deliberately no `task` here. It was a parameter once, and the name it produced —
/// `review-coder-output-confirm.css` — described the sentence that asked for the file rather than
/// the file. Everything named now comes from the answer itself. `agent` only appears in the
/// fallback, never in a preferred name.
pub fn from_answer(answer: &str, agent: &str) -> Vec<Produced> {
    let mut out: Vec<Produced> = Vec::new();
    let mut used: HashSet<String> = HashSet::new();
    // The first name produced for each kind. A later block of the same kind that names itself
    // nothing continues that stem (`index.html` then `index-2.html`) instead of falling through
    // to the task name, which would file two halves of one page as `index.html` and
    // `shop-page.html` — two names a person would not connect.
    let mut first_of_kind: HashMap<String, String> = HashMap::new();
    // The page's own stem, once it is known. A stylesheet and a script belong to the page that
    // loads them, so `zitouni-olive-oil-press.css` beside `zitouni-olive-oil-press.html` is the
    // name a person expects; `styles.css` beside it is a file they have to open to identify.
    let mut page_stem: Option<String> = None;
    let mut fences = blocks(answer);
    // A page sorts first: when a model returns html, css and js for one small site, the page is
    // the thing a person opens, and the preview should default to it.
    fences.sort_by_key(|block| {
        !Kind::from_fence(&block.tag).is_some_and(|(kind, _)| kind.is_page())
    });

    // What the page says its own files are called. This is the interface between the blocks, and
    // ignoring it is how a page came to ask for `styles.css` while its stylesheet was saved as
    // `elevate-every-moment-your-clothing-brand.css`: the file existed, the page could not find
    // it, and the result rendered unstyled as though the model had written bad CSS.
    let page_html = fences
        .iter()
        .find(|block| Kind::from_fence(&block.tag).is_some_and(|(kind, _)| kind.is_page()))
        .map(|block| block.code.clone())
        .unwrap_or_default();
    let references = crate::assets_link::wanted(&page_html);
    let mut claimed: HashSet<String> = HashSet::new();
    let mut seen_bodies: HashSet<String> = HashSet::new();

    for (index, block) in fences.iter().enumerate() {
        let Some((kind, ext)) = Kind::from_fence(&block.tag) else {
            continue;
        };
        if block.code.trim().is_empty() {
            continue;
        }
        // The same code twice in one answer is one file. A pipeline where the UI agent writes
        // the page and the QA agent returns it again — "here is the verified, final version" —
        // used to save both, so the workspace held `index.html` and
        // `zitouni-olive-oil-press.html` for one page and nothing said which was which. Compared
        // on the trimmed text, because a trailing newline is not a different page.
        let body = block.code.trim();
        if !seen_bodies.insert(body.to_string()) {
            continue;
        }
        let wanted = declared_name(block, kind)
            .or_else(|| kind.is_page().then(|| title_name(&block.code)).flatten())
            // The page's own reference outranks every guess: a name the markup already uses is
            // the only one that makes the two files work together.
            .or_else(|| {
                references
                    .iter()
                    .find(|r| r.kind.extension() == ext && !claimed.contains(&r.name))
                    .map(|r| r.name.clone())
            })
            .or_else(|| first_of_kind.get(ext).cloned())
            // Siblings follow the page. Only after the model's own declaration and the page's own
            // reference, both of which are stronger evidence than "it is the second file".
            .or_else(|| page_stem.as_ref().map(|stem| format!("{stem}.{ext}")))
            // The task name was tried here and produced `review-coder-output-confirm.css`: a
            // stylesheet named after the sentence that asked for it, which nobody can connect to
            // the page it styles. A page is named after itself, and its siblings after the page.
            .unwrap_or_else(|| positional(kind, index, agent));
        let name = unique(&wanted, ext, &mut used);
        claimed.insert(name.clone());
        // The first page names its siblings; a second page is a second document, not a second
        // parent, so this is set once.
        if kind.is_page() && page_stem.is_none() {
            page_stem = name.rsplit_once('.').map(|(stem, _)| stem.to_string());
        }
        first_of_kind.entry(ext.to_string()).or_insert_with(|| name.clone());
        out.push(Produced { name, lang: ext.to_string(), content: block.code.clone() });
    }
    if let Some(page) = out.iter().position(|file| file.lang == "html") {
        out[..=page].rotate_right(1);
    }
    out
}

/// One fenced block, exactly as the model wrote it.
pub(crate) struct Block {
    pub(crate) tag: String,
    pub(crate) code: String,
}

/// Split a markdown answer into fenced blocks. An unterminated fence ends at the end of the
/// answer rather than being dropped: a stream that stopped mid-block still produced the code.
fn blocks(answer: &str) -> Vec<Block> {
    let mut out = Vec::new();
    let mut lines = answer.lines();
    while let Some(line) = lines.next() {
        let trimmed = line.trim_start();
        let Some(rest) = trimmed.strip_prefix("```") else {
            continue;
        };
        let tag = rest.trim().to_string();
        let mut code = Vec::new();
        for inner in lines.by_ref() {
            if inner.trim_start().starts_with("```") {
                break;
            }
            code.push(inner);
        }
        out.push(Block { tag, code: code.join("\n") });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::naming::slug;

    fn names(answer: &str) -> Vec<String> {
        from_answer(answer, "ui-designer").into_iter().map(|f| f.name).collect()
    }

    #[test]
    fn a_declared_name_wins_over_everything_else() {
        let page = "```html\n<!-- index.html -->\n<!doctype html><title>Shop</title>\n```";
        assert_eq!(names(page), vec!["index.html"]);
        assert_eq!(names("```js\n// cart.js\nconsole.log(1)\n```"), vec!["cart.js"]);
    }

    #[test]
    fn the_page_names_its_own_stylesheet_and_script() {
        // The page asks for `styles.css` and `script.js` and names itself nothing. Before this,
        // those two files were saved under a name derived from the request, and the page could not
        // find them: it rendered unstyled while its console filled with 404s and nothing anywhere
        // said the two names had disagreed.
        let answer = "```html\n<link rel=\"stylesheet\" href=\"styles.css\">\
                      <script src=\"script.js\"></script>\n```\n```css\nbody{color:red}\n```\
                      \n```js\nconsole.log(1)\n```";
        // The page has nothing to name itself, so it is a page; the stylesheet and script are
        // named by what the markup asks for.
        assert_eq!(names(answer), vec!["page.html", "styles.css", "script.js"]);
    }

    #[test]
    fn a_reference_does_not_beat_a_declared_name() {
        // A model that writes `/* brand.css */` and links `brand.css` is being consistent, so the
        // declared name wins. The page's reference is the tiebreaker for an unnamed block, not an
        // override of a file the author named.
        let answer =
            "```html\n<link href=\"brand.css\">\n```\n```css\n/* brand.css */\nbody{}\n```";
        assert_eq!(names(answer), vec!["page.html", "brand.css"]);
    }

    #[test]
    fn the_page_title_names_a_page_nobody_named() {
        let answer = concat!(
            "```html\n<!doctype html><html><head>",
            "<title>Pricing — Shop</title></head></html>\n```"
        );
        assert_eq!(names(answer), vec!["pricing-shop.html"]);
    }

    /// The reported bug: a stylesheet called `review-coder-output-confirm.css`, named after the
    /// sentence that asked for the page rather than the page itself. A sibling file is now named
    /// after the page it belongs to.
    #[test]
    fn a_stylesheet_is_named_after_its_page_not_after_the_request() {
        let answer = concat!(
            "```html\n<!doctype html><html><head>",
            "<title>Zitouni Olive Oil Press Sfax</title></head></html>\n```\n\n",
            "```css\n:root{--ink:#111}\n```"
        );
        // Five words of title, so the page is `zitouni-olive-oil-press-sfax.html`; the stylesheet
        // follows the page it styles.
        assert_eq!(names(answer), vec!["zitouni-olive-oil-press-sfax.css"]);
    }

    /// A title is written for a browser tab, so it is a sentence. Five words is enough to identify
    /// a page and short enough to read in the row that shows it.
    #[test]
    fn a_long_page_title_is_shortened_to_a_name() {
        let answer = concat!(
            "```html\n<!doctype html><html><head>",
            "<title>Urban Thread Co. – Minimal Clothing Brand Landing Page</title>",
            "</head></html>\n```"
        );
        assert_eq!(names(answer), vec!["urban-thread-co-minimal-clothing.html"]);
    }

    #[test]
    fn a_positional_fallback_is_a_word_not_an_identifier() {
        let answer = "```css\n.a{color:red}\n```";
        assert_eq!(names(answer), vec!["styles.css"]);
        // The bug this replaces: `q14261_chat.html` and `frontend_2_3.css`.
        for name in names("```html\n<b>x</b>\n```\n```css\n.a{}\n```") {
            assert!(!name.contains('_'), "{name} still looks like an identifier");
            assert!(
                !name.starts_with(|c: char| c.is_ascii_digit()),
                "{name} begins with a number, which is how identifiers are made"
            );
        }
    }

    #[test]
    fn two_files_of_the_same_kind_never_share_a_name() {
        let answer = "```html\n<!-- index.html -->\n<b>1</b>\n```\n```html\n<b>2</b>\n```";
        let got = names(answer);
        assert_eq!(got.len(), 2);
        assert_ne!(got[0], got[1], "the second file would have overwritten the first");
        assert_eq!(got[1], "index-2.html");
    }

    #[test]
    fn one_deliverable_shares_one_name_across_extensions() {
        // A page, its stylesheet and its script are one thing: `page.css` beside `page.html`,
        // not `page-2.css`.
        let answer = "```html\n<b>hi</b>\n```\n```css\n.a{}\n```\n```js\nx()\n```";
        assert_eq!(names(answer), vec!["page.html", "page.css", "page.js"]);
    }

    #[test]
    fn the_page_comes_first_so_the_preview_opens_the_page() {
        let answer = "```css\n.a{color:red}\n```\n```js\nx()\n```\n```html\n<b>hi</b>\n```";
        let files = from_answer(answer, "frontend");
        assert_eq!(files[0].lang, "html", "a person opens the page first");
        assert_eq!(files.len(), 3);
    }

    #[test]
    fn a_name_can_never_leave_its_directory() {
        let answer = "```html\n// ../../etc/passwd\n<b>x</b>\n```";
        for name in names(answer) {
            assert!(!name.contains('/'), "{name} is a path, not a name");
            assert!(!name.contains(".."), "{name} can escape");
        }
        assert_eq!(slug("../../etc/passwd"), "etc-passwd");
        assert_eq!(slug("Ünïcode  Name!!"), "n-code-name");
    }

    #[test]
    fn a_fence_that_is_only_an_illustration_is_not_a_file() {
        let answer = "```rust\nfn main() {}\n```\n```bash\ncargo test\n```";
        assert!(names(answer).is_empty(), "no deliverable, no files");
    }

    #[test]
    fn an_unterminated_fence_still_produces_its_file() {
        // A stream that stopped mid-answer must not lose the code it already wrote.
        let answer = "```html\n<title>Draft</title>\n<div>half";
        assert_eq!(names(answer), vec!["draft.html"]);
    }

    #[test]
    fn a_fence_tag_carries_an_extension_and_not_a_path() {
        assert_eq!(Kind::from_fence("HTML"), Some((Kind::Html, "html")));
        assert_eq!(Kind::from_fence(" js "), Some((Kind::Js, "js")));
        assert_eq!(Kind::from_fence("ts"), Some((Kind::Js, "js")));
        assert_eq!(Kind::from_fence("rust"), None);
        assert_eq!(Kind::from_fence(""), None);
    }

    /// The bug a person sees as "two html pages and I don't know what they are for": a pipeline
    /// where the UI agent writes the page and the QA agent then returns the same page again, with
    /// its own `<!-- index.html -->`-style name or with none. Both are the same page, and two
    /// copies of one page in the workspace is a question the person should never have to ask.
    #[test]
    fn one_page_is_written_once_even_when_two_agents_return_it() {
        let page = "<!DOCTYPE html><html><head><title>Zitouni Press</title></head>\
                    <body><h1>Zitouni</h1></body></html>";
        let answer =
            format!("```html\n{page}\n```\n\nQA findings: verified.\n\n```html\n{page}\n```");
        let files = from_answer(&answer, "qa");
        assert_eq!(files.len(), 1, "the same page must not be saved twice: {:?}",
            files.iter().map(|f| f.name.clone()).collect::<Vec<_>>());
        assert_eq!(files[0].lang, "html");
    }

    /// Two genuinely different pages are still two files — the dedupe is about identical content,
    /// not about a model returning more than one page.
    #[test]
    fn two_different_pages_are_both_kept() {
        let one = "<html><head><title>Pricing</title></head><body>a</body></html>";
        let two = "<html><head><title>Contact</title></head><body>b</body></html>";
        let answer = format!("```html\n{one}\n```\n\n```html\n{two}\n```");
        let names = names(&answer);
        assert_eq!(names.len(), 2, "distinct pages must both survive: {names:?}");
    }
}
