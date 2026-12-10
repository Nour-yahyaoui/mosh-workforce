//! The names a page expects its own files to have.
//!
//! A generated site is one answer split across fenced blocks, and the markup is the only place
//! that says how the pieces fit together: `<link href="styles.css">` and `<script
//! src="script.js">`. Those are the names the model will use again if you ask it to change the
//! page, so they are not decoration — they are the interface between the files.
//!
//! Naming each block independently ignores that, and the failure is silent and confusing. A CSS
//! block that names itself nothing gets a name derived from the task
//! (`elevate-every-moment-your-clothing-brand.css`) or from the model's own comment
//! (`index-html-style-css.css`), while the page goes on asking for `styles.css`. The file exists,
//! the page cannot find it, and the result renders unstyled — which reads as though the model
//! wrote bad CSS. It did not. The two names never met.
//!
//! So: read what the page asks for, and give a file that name when the model did not name it
//! itself. A declared name still wins, because a model that writes `/* brand.css */` and then
//! links `brand.css` is being consistent and should be believed.

/// A file the page refers to, in the order it was first mentioned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    /// The file name as written in the markup, path-free: `styles.css`, `assets/app.js` →
    /// `app.js`, after the last slash.
    pub name: String,
    /// Which kind of block can satisfy it.
    pub kind: ReferenceKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceKind {
    Css,
    Js,
}

impl ReferenceKind {
    /// The extension a satisfying file must carry.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Css => "css",
            Self::Js => "js",
        }
    }
}

/// Every local stylesheet and script the markup asks for, deduplicated, in first-seen order.
///
/// Remote and inline references are skipped: a page that loads `https://cdn.example/x.css` is not
/// asking for a file in this answer, and one that uses `<style>` or `<script>` with a body needs
/// nothing named at all.
pub fn wanted(html: &str) -> Vec<Reference> {
    let lower = html.to_ascii_lowercase();
    let mut out: Vec<Reference> = Vec::new();
    for (attribute, kind) in [("href", ReferenceKind::Css), ("src", ReferenceKind::Js)] {
        let mut from = 0;
        while let Some(offset) = lower[from..].find(attribute) {
            let at = from + offset;
            // `href` inside `data-href` is not an attribute reference.
            let preceded_by_letter = at > 0
                && lower[..at]
                    .chars()
                    .next_back()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
            from = at + attribute.len();
            if preceded_by_letter {
                continue;
            }
            let Some(value) = value_after(&html[from..]) else {
                continue;
            };
            let Some(name) = local_name(&value) else {
                continue;
            };
            // A stylesheet attribute is not a script and vice versa. The tag decides, because
            // `href` also appears on `<a>` and `src` on `<img>`.
            let Ok(extension) = extension_of(&name) else {
                continue;
            };
            if extension != kind.extension() {
                continue;
            }
            if !out.iter().any(|seen| seen.name == name) {
                out.push(Reference { name, kind });
            }
        }
    }
    out
}

/// `="value"` or `=value` after an attribute name, unquoted.
fn value_after(rest: &str) -> Option<String> {
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('=')?.trim_start();
    let mut value = String::new();
    match rest.chars().next()? {
        quote @ ('"' | '\'') => {
            let body = &rest[1..];
            let end = body.find(quote)?;
            value.push_str(&body[..end]);
        }
        _ => {
            for c in rest.chars() {
                if c.is_whitespace() || c == '>' || c == '/' {
                    break;
                }
                value.push(c);
            }
        }
    }
    (!value.is_empty()).then_some(value)
}

/// A reference that names a file in this answer, rather than a URL or an inline fragment.
fn local_name(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    // What a page may not be asking for: a scheme (http:, data:, blob:, mailto:), a protocol
    // relative URL, a root-relative path, or a bare fragment.
    if raw.contains(':') || raw.starts_with("//") || raw.starts_with('/') || raw.starts_with('#') {
        return None;
    }
    let path = raw.split(['?', '#']).next()?;
    let mut file: Option<&str> = None;
    for segment in path.split(['/', '\\']) {
        // A reference that climbs is not a file in this answer, and the answer has to be decided
        // on the whole path: `../../etc/passwd.css` ends in a harmless looking `passwd.css`, so
        // reading only the tail -- which is what this did at first -- accepted it.
        if segment == ".." {
            return None;
        }
        if !segment.is_empty() && segment != "." {
            file = Some(segment);
        }
    }
    file.map(str::to_string)
}

fn extension_of(name: &str) -> Result<String, ()> {
    match name.rsplit_once('.') {
        Some((_, extension)) if !extension.is_empty() => Ok(extension.to_ascii_lowercase()),
        _ => Err(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(html: &str) -> Vec<String> {
        wanted(html).into_iter().map(|r| r.name).collect()
    }

    #[test]
    fn a_page_names_its_stylesheet_and_script() {
        let html = r#"<html><head><link rel="stylesheet" href="styles.css"></head>
                      <body><script src="script.js"></script></body></html>"#;
        assert_eq!(names(html), vec!["styles.css", "script.js"]);
    }

    #[test]
    fn single_quotes_and_no_quotes_are_both_read() {
        assert_eq!(names("<link rel='stylesheet' href='brand.css'>"), vec!["brand.css"]);
        assert_eq!(names("<script src=app.js></script>"), vec!["app.js"]);
        assert_eq!(names("<link href=\"a.css?v=2\">"), vec!["a.css"]);
    }

    #[test]
    fn a_nested_path_is_reduced_to_its_file_name() {
        // The preview serves one flat folder; the file is still the one the page asked for.
        assert_eq!(names("<link href=\"assets/css/site.css\">"), vec!["site.css"]);
        assert_eq!(names("<script src=\"./js/main.js\"></script>"), vec!["main.js"]);
    }

    #[test]
    fn remote_and_inline_references_are_ignored() {
        // None of these is a file in this answer, so none of them should be created to match.
        for html in [
            r#"<link href="https://cdn.example/x.css">"#,
            r#"<link href="//cdn.example/x.css">"#,
            r#"<link href="data:text/css,body{}">"#,
            r#"<script src="https://cdn.example/lib.js"></script>"#,
            r#"<link href="/absolute/x.css">"#,
            r#"<style>body{}</style>"#,
            r#"<script>console.log(1)</script>"#,
            r#"<a href="page.html">x</a>"#,
            r#"<img src="photo.png">"#,
        ] {
            let found = names(html);
            assert!(found.is_empty(), "{html} yielded {found:?}");
        }
    }

    #[test]
    fn the_extension_decides_not_the_attribute() {
        // A page can link a stylesheet with `href` and also link a page with `href`; only the CSS
        // one names a block this answer can produce.
        let linked = r#"<link href="theme.css"><a href="about.html">x</a>"#;
        assert_eq!(names(linked), vec!["theme.css"]);
    }

    #[test]
    fn duplicates_are_mentioned_once() {
        let html = r#"<link href="a.css"><link href="a.css"><script src="a.js"></script>
                      <script src="a.js"></script>"#;
        assert_eq!(names(html), vec!["a.css", "a.js"]);
    }

    #[test]
    fn a_data_attribute_that_contains_href_is_not_a_reference() {
        // The check that `data-href` is not read as `href`; otherwise a page's own metadata would
        // invent file names.
        assert!(names(r#"<div data-href="ghost.css"></div>"#).is_empty());
    }

    #[test]
    fn the_path_that_escapes_is_not_followed() {
        // Every one of these ends in a plausible stylesheet name. Reading only the last segment --
        // which is what this did at first -- accepted all of them, so the test that caught it is
        // worth keeping wide.
        for html in [
            r#"<link href="../../etc/passwd.css">"#,
            r#"<link href="../secret.css">"#,
            r#"<link href="assets/../../../x.css">"#,
            r#"<script src="..\..\x.js"></script>"#,
        ] {
            let found = names(html);
            assert!(found.is_empty(), "{html} yielded {found:?}");
        }
    }

    #[test]
    fn a_dot_in_a_file_name_is_not_a_climb() {
        // The reason the check looks at whole segments instead of searching for `..`: these two
        // are ordinary names, and a substring search would have refused them.
        assert_eq!(names(r#"<link href=".config.css">"#), vec![".config.css"]);
        assert_eq!(names(r#"<link href="v1..2.css">"#), vec!["v1..2.css"]);
        assert_eq!(names(r#"<link href="./styles.css">"#), vec!["styles.css"]);
    }

    #[test]
    fn the_kind_matches_the_request() {
        let wanted = wanted(r#"<link href="s.css"><script src="s.js"></script>"#);
        assert_eq!(wanted[0].kind, ReferenceKind::Css);
        assert_eq!(wanted[1].kind, ReferenceKind::Js);
        assert_eq!(ReferenceKind::Css.extension(), "css");
        assert_eq!(ReferenceKind::Js.extension(), "js");
    }
}
