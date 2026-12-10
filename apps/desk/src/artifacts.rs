//! What a produced file is called.
//!
//! A model answers in fenced blocks. Those blocks have to become files a person recognises, so
//! the name of a file is part of the answer, not an implementation detail: `q14261_chat.html` is
//! a name nobody asked for and nobody can find afterwards.
//!
//! The rules, in the order they apply:
//!
//! 1. A name the model itself declared wins — a first-line comment (`// shop.js`), a
//!    `title` attribute, or the `<!-- index.html -->` habit. The author of the code knows what
//!    the file is; guessing over that would be rude and usually wrong.
//! 2. Otherwise the page's own `<title>` becomes the name, because that is the word a person
//!    uses to talk about the file.
//! 3. Otherwise the task being performed names it: "build a pricing page" produces
//!    `pricing-page.html`. Only when none of those exist does a positional fallback apply, and it
//!    is still a word a person can read (`page.html`, `app.js`) rather than an identifier.
//!
//! Names are file names, never paths: everything goes through [`slug`] so a model cannot write
//! `../../etc/passwd`.

use std::collections::HashSet;

use crate::naming::{declared_name, positional, task_name, title_name, unique};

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
/// `task` is the goal being worked on — it is the most human word available when a model returns
/// three anonymous blocks. `agent` only appears in the fallback, never in a preferred name.
pub fn from_answer(answer: &str, task: &str, agent: &str) -> Vec<Produced> {
    let mut out: Vec<Produced> = Vec::new();
    let mut used: HashSet<String> = HashSet::new();
    // The first name produced for each kind. A later block of the same kind that names itself
    // nothing continues that stem (`index.html` then `index-2.html`) instead of falling through
    // to the task name, which would file two halves of one page as `index.html` and
    // `shop-page.html` — two names a person would not connect.
    let mut first_of_kind: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut fences = blocks(answer);
    // A page sorts first: when a model returns html, css and js for one small site, the page is
    // the thing a person opens, and the preview should default to it.
    fences.sort_by_key(|block| !Kind::from_fence(&block.tag).map(|(kind, _)| kind.is_page()).unwrap_or(false));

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

    for (index, block) in fences.iter().enumerate() {
        let Some((kind, ext)) = Kind::from_fence(&block.tag) else {
            continue;
        };
        if block.code.trim().is_empty() {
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
            .or_else(|| task_name(task))
            .unwrap_or_else(|| positional(kind, index, agent));
        let name = unique(&wanted, ext, &mut used);
        claimed.insert(name.clone());
        first_of_kind.entry(ext.to_string()).or_insert_with(|| name.clone());
        out.push(Produced { name, lang: ext.to_string(), content: block.code.clone() });
    }
    if let Some(page) = out.iter().position(|file| file.lang == "html") {
        out[..=page].rotate_right(1);
    }
    out
}

/// Turn a runnable answer into named files on disk, and return what was written. Naming and saving
/// live together because a name that never reaches the disk is a promise the surface cannot keep.
pub async fn save_produced(
    storage: &crate::storage::DeskStorage,
    chat_id: &str,
    answer: &str,
    task: &str,
    agent_id: &str,
    run_id: &str,
) -> Vec<crate::models::ArtifactFile> {
    // One answer, one folder. Without it, two answers that both produce `index.html` are the same
    // file: the second silently replaced the first and the preview showed whichever arrived last.
    let folder = crate::preview::folder_for(task, run_id);
    let mut saved = Vec::with_capacity(3);
    for file in from_answer(answer, task, agent_id) {
        saved.push(
            storage
                .save_published(chat_id, &folder, &file.name, &file.lang, &file.content, agent_id)
                .await,
        );
    }
    saved
}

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

    fn names(answer: &str, task: &str) -> Vec<String> {
        from_answer(answer, task, "ui-designer").into_iter().map(|f| f.name).collect()
    }

    #[test]
    fn a_declared_name_wins_over_everything_else() {
        let page = "```html\n<!-- index.html -->\n<!doctype html><title>Shop</title>\n```";
        assert_eq!(names(page, "build a shop"), vec!["index.html"]);
        assert_eq!(names("```js\n// cart.js\nconsole.log(1)\n```", "build a shop"), vec!["cart.js"]);
    }

    #[test]
    fn the_page_names_its_own_stylesheet_and_script() {
        // The reported bug, exactly. The page asks for `styles.css` and `script.js`; the blocks
        // name themselves nothing. Before this, those two files were saved as
        // `clothing-brand-page.css` and `clothing-brand-page.js` -- derived from the task -- and
        // the page could not find them, so it rendered unstyled while its console filled with
        // 404s and nothing anywhere said the two names had disagreed.
        let answer = "```html\n<link rel=\"stylesheet\" href=\"styles.css\"><script src=\"script.js\"></script>\n```\n```css\nbody{color:red}\n```\n```js\nconsole.log(1)\n```";
        // The page takes the task name (it declares none and has no <title>); the stylesheet and
        // script are named by what the markup asks for. Before this change those two were
        // `clothing-brand-page.css` and `clothing-brand-page.js`, and the page asked for
        // `styles.css` -- the files existed, the page could not find them.
        assert_eq!(
            names(answer, "build a clothing brand page"),
            vec!["clothing-brand-page.html", "styles.css", "script.js"]
        );
    }

    #[test]
    fn the_page_naming_its_files_beats_the_task_naming_them() {
        // The same answer without a page to consult: the task names the stylesheet, which is how
        // the mismatch happened in the first place. This is the contrast that makes the fix
        // legible rather than a coincidence.
        assert_eq!(
            names("```css\nbody{color:red}\n```", "build a clothing brand page"),
            vec!["clothing-brand-page.css"]
        );
    }

    #[test]
    fn a_reference_does_not_beat_a_declared_name() {
        // A model that writes `/* brand.css */` and links `brand.css` is being consistent, so the
        // declared name wins. The page's reference is the tiebreaker for an unnamed block, not an
        // override of a file the author named.
        let answer = "```html\n<link href=\"brand.css\">\n```\n```css\n/* brand.css */\nbody{}\n```";
        assert_eq!(names(answer, "build a shop"), vec!["shop.html", "brand.css"]);
    }

    #[test]
    fn the_page_title_names_a_page_nobody_named() {
        let answer = concat!(
            "```html\n<!doctype html><html><head>",
            "<title>Pricing — Shop</title></head></html>\n```"
        );
        assert_eq!(names(answer, "build me a pricing page"), vec!["pricing-shop.html"]);
    }

    #[test]
    fn the_task_names_the_files_when_the_model_says_nothing() {
        let answer = "```html\n<div>hi</div>\n```";
        let task = "build me a pricing page for the shop";
        assert_eq!(names(answer, task), vec!["pricing-page-shop.html"]);
    }

    #[test]
    fn a_positional_fallback_is_a_word_not_an_identifier() {
        let answer = "```css\n.a{color:red}\n```";
        assert_eq!(names(answer, ""), vec!["styles.css"]);
        // The bug this replaces: `q14261_chat.html` and `frontend_2_3.css`.
        for name in names("```html\n<b>x</b>\n```\n```css\n.a{}\n```", "") {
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
        let got = names(answer, "a page");
        assert_eq!(got.len(), 2);
        assert_ne!(got[0], got[1], "the second file would have overwritten the first");
        assert_eq!(got[1], "index-2.html");
    }

    #[test]
    fn one_deliverable_shares_one_name_across_extensions() {
        // A page, its stylesheet and its script are one thing: `shop-page.css` beside
        // `shop-page.html`, not `shop-page-2.css`.
        let answer = "```html\n<b>hi</b>\n```\n```css\n.a{}\n```\n```js\nx()\n```";
        assert_eq!(
            names(answer, "shop page"),
            vec!["shop-page.html", "shop-page.css", "shop-page.js"]
        );
    }

    #[test]
    fn the_page_comes_first_so_the_preview_opens_the_page() {
        let answer = "```css\n.a{color:red}\n```\n```js\nx()\n```\n```html\n<b>hi</b>\n```";
        let files = from_answer(answer, "shop page", "frontend");
        assert_eq!(files[0].lang, "html", "a person opens the page first");
        assert_eq!(files.len(), 3);
    }

    #[test]
    fn a_name_can_never_leave_its_directory() {
        let answer = "```html\n// ../../etc/passwd\n<b>x</b>\n```";
        for name in names(answer, "../../secret") {
            assert!(!name.contains('/'), "{name} is a path, not a name");
            assert!(!name.contains(".."), "{name} can escape");
        }
        assert_eq!(slug("../../etc/passwd"), "etc-passwd");
        assert_eq!(slug("Ünïcode  Name!!"), "n-code-name");
    }

    #[test]
    fn a_fence_that_is_only_an_illustration_is_not_a_file() {
        let answer = "```rust\nfn main() {}\n```\n```bash\ncargo test\n```";
        assert!(names(answer, "explain this").is_empty(), "no deliverable, no files");
    }

    #[test]
    fn an_unterminated_fence_still_produces_its_file() {
        // A stream that stopped mid-answer must not lose the code it already wrote.
        let answer = "```html\n<title>Draft</title>\n<div>half";
        assert_eq!(names(answer, "a draft"), vec!["draft.html"]);
    }

    #[test]
    fn a_fence_tag_carries_an_extension_and_not_a_path() {
        assert_eq!(Kind::from_fence("HTML"), Some((Kind::Html, "html")));
        assert_eq!(Kind::from_fence(" js "), Some((Kind::Js, "js")));
        assert_eq!(Kind::from_fence("ts"), Some((Kind::Js, "js")));
        assert_eq!(Kind::from_fence("rust"), None);
        assert_eq!(Kind::from_fence(""), None);
    }
}
