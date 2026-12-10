//! How a produced file gets its name.
//!
//! The rules live here rather than in `artifacts.rs` because naming is the part worth reading on
//! its own: a file called `q14261_chat.html` is a file nobody asked for and nobody can find
//! again, and the difference between that and `pricing-page.html` is this module.
//!
//! The order is: what the model declared, then what the page's own `<title>` says, then what the
//! page *references* (handled by the caller, since it needs all the blocks), then the task, then
//! a readable positional fallback.

use std::collections::HashSet;

use crate::artifacts::Kind;

/// A name the model declared: a leading comment, or the page's own title, or an `id` on the
/// root element. Only what is unambiguous; anything else falls through rather than misleads.
pub(crate) fn declared_name(block: &crate::artifacts::Block, kind: Kind) -> Option<String> {
    let first = block.code.lines().next()?.trim();
    let stripped = first
        .strip_prefix("//")
        .or_else(|| first.strip_prefix("<!--"))
        .or_else(|| first.strip_prefix("/*"))
        .or_else(|| first.strip_prefix("#"))
        .unwrap_or("")
        .trim()
        .trim_end_matches("-->")
        .trim_end_matches("*/")
        .trim();
    if let Some(name) = file_like(stripped) {
        return Some(name);
    }
    if kind.is_page() {
        if let Some(name) = attribute(&block.code, "title") {
            let name = file_like(&name).unwrap_or_else(|| slug(&name));
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    None
}

/// A page's `<title>` element, which is what a browser tab would say.
pub(crate) fn title_name(html: &str) -> Option<String> {
    let lower = html.to_ascii_lowercase();
    let start = lower.find("<title")?;
    let open_end = lower[start..].find('>')? + start;
    let close = lower[open_end..].find("</title>")? + open_end;
    let text = html[open_end + 1..close].trim();
    let name = slug(text);
    (!name.is_empty()).then_some(name)
}

/// The value of `attribute="…"`, when it is present and short enough to be a name.
pub(crate) fn attribute(source: &str, attribute: &str) -> Option<String> {
    let lower = source.to_ascii_lowercase();
    let at = lower.find(&format!("{attribute}=\""))? + attribute.len() + 2;
    let end = source[at..].find('"')? + at;
    let value = source[at..end].trim();
    (!value.is_empty() && value.len() < 60).then(|| value.to_string())
}

/// Treat a declared string as a file name when it looks like one: something, a dot, an extension.
pub(crate) fn file_like(candidate: &str) -> Option<String> {
    if candidate.is_empty() || candidate.len() > 64 || candidate.contains(' ') {
        return None;
    }
    let (stem, ext) = candidate.rsplit_once('.')?;
    let plausible = !stem.is_empty()
        && !ext.is_empty()
        && ext.len() <= 8
        && ext.chars().all(|c| c.is_ascii_alphanumeric());
    if !plausible {
        return None;
    }
    let stem = slug(stem);
    (!stem.is_empty()).then(|| format!("{stem}.{}", ext.to_ascii_lowercase()))
}

/// The task as a file name: "build me a pricing page for the shop" → `pricing-page-shop`.
///
/// Stop words are dropped and the result is capped at four words, because a file name made of a
/// whole sentence is no better than an identifier.
pub(crate) fn task_name(task: &str) -> Option<String> {
    const STOP: &[&str] = &[
        "a", "an", "the", "me", "my", "our", "please", "build", "make", "create", "generate",
        "write", "add", "for", "with", "to", "of", "and", "in", "on", "using", "use", "that",
        "this", "can", "you", "i", "want", "need", "it", "is", "be", "some", "new",
    ];
    let words: Vec<String> = task
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| word.to_ascii_lowercase())
        .filter(|word| !STOP.contains(&word.as_str()) && word.len() > 1)
        .take(4)
        .collect();
    let joined = slug(&words.join("-"));
    (!joined.is_empty()).then_some(joined)
}

/// The last resort: a readable word for the kind, numbered only if that word is taken.
pub(crate) fn positional(kind: Kind, index: usize, _agent: &str) -> String {
    let base = match kind {
        Kind::Html => "page",
        Kind::Js => "script",
        Kind::Css => "styles",
        Kind::Json => "data",
        Kind::Other => "file",
    };
    if index == 0 {
        base.to_string()
    } else {
        format!("{base}-{}", index + 1)
    }
}

/// Deduplicate within one answer: two files cannot both be `index.html`, and silently
/// overwriting the first is the kind of data loss that is only noticed later.
///
/// Uniqueness is by full name, not by stem: one deliverable is normally a page, a stylesheet and
/// a script sharing a name, and `shop-page.css` beside `shop-page.html` is what a person
/// expects. Only a second file of the *same* extension is numbered.
pub(crate) fn unique(wanted: &str, ext: &str, used: &mut HashSet<String>) -> String {
    let stem = wanted.rsplit_once('.').map_or(wanted, |(stem, _)| stem);
    let stem = if stem.is_empty() { "file" } else { stem };
    let mut name = format!("{stem}.{ext}");
    let mut count = 1;
    while used.contains(&name) {
        count += 1;
        name = format!("{stem}-{count}.{ext}");
    }
    used.insert(name.clone());
    name
}

/// Lowercase, ASCII-only words joined by single hyphens. The one place a name is made safe:
/// path separators and dots cannot survive it, so a file can never escape its directory.
pub fn slug(raw: &str) -> String {
    let mut out = String::new();
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    out.trim_matches('-').to_string()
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

