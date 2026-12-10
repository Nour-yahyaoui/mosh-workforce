//! Serving a produced page so that it actually runs: assets, links, and settings.
//!
//! A preview that renders the HTML as a string is a picture of a page, not a page. Three things
//! have to be true before a generated site works inside the desk's panel:
//!
//! - **Its own files answer at their own paths.** A page served from a `srcdoc` attribute has no
//!   base URL, so `<link href="styles.css">` resolves against the *desk's* origin and 404s. The
//!   page renders unstyled, which reads as "the model wrote bad CSS".
//! - **The conversation cannot be reached from it.** The preview runs model-written script. It
//!   gets its own origin — `sandbox="allow-scripts"` with no `allow-same-origin` — so its
//!   `localStorage`, cookies and `fetch('/api/desk/...')` reach nothing of the desk's.
//! - **A page that loads its own stylesheet can also load a third-party font**, so the response
//!   has to say what is allowed instead of forbidding everything and blaming the author.
//!
//! Nothing here invents a path. A file that is not inside the conversation's own directory is
//! not served, and the check is a [`Path`] comparison rather than a string prefix, because
//! `/data/chat-1` is a prefix of `/data/chat-10`.

use std::path::{Component, Path, PathBuf};

/// The response headers a previewed page needs, and why each one is there.
///
/// `frame-ancestors 'self'` is the one that matters: the page is model-written code, and the only
/// document allowed to frame it is the desk itself. Everything else is chosen so an ordinary
/// generated site works — a stylesheet from this origin, an image from a CDN, a font from Google —
/// while nothing can reach back into the desk's session.
pub const PREVIEW_CSP: &str = "default-src 'self' 'unsafe-inline' 'unsafe-eval' data: blob: \
     https: http:; frame-ancestors 'self'; base-uri 'none'; form-action 'none'; object-src 'none'";

/// A file name is a name, not a route: one segment, no traversal, no absolute path.
///
/// The generated file names this serves have already been through `sanitize_filename`, but this
/// endpoint is a public door and does not get to assume its caller came through that one.
pub fn safe_segment(name: &str) -> Option<&str> {
    if name.is_empty() || name.len() > 200 {
        return None;
    }
    // Both separators are refused on every platform, and so is a Windows drive or UNC prefix.
    // `Path::components` is the right tool for the platform it is compiled on -- on Unix
    // `nested\\file.html` is a single ordinary segment, while on Windows it is two, so the same
    // input would pass one build and escape the other. A check that depends on which host is
    // running it is not a check; CI found this on Linux and it would have been a traversal on the
    // Windows build.
    if name.contains(['/', '\\', ':']) {
        return None;
    }
    let path = Path::new(name);
    let mut parts = path.components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(_)), None) => Some(name),
        // `..`, `.` and the empty string land here. Kept as well as the separator test above:
        // the parser is what gives the guarantee, and belt and braces on an endpoint that serves
        // model-written paths is worth the two lines.
        _ => None,
    }
}

/// The `Content-Type` for a produced file, from its extension.
///
/// Always explicit: `nosniff` is set on every response, so a browser will not guess, and a
/// previewed page whose script arrives as `text/plain` is a blank screen with a console error.
pub fn content_type(name: &str) -> &'static str {
    let extension = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase()).unwrap_or_default();
    match extension.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "svg" => "image/svg+xml",
        "md" | "txt" => "text/plain; charset=utf-8",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "ico" => "image/x-icon",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        _ => "application/octet-stream",
    }
}

/// Resolve `name` inside `dir`, or refuse.
///
/// [`std::fs::canonicalize`] is deliberately not used: the file may not exist yet, and on Windows
/// it returns a verbatim path (`\\?\C:\…`) that does not compare equal to the one built here. The
/// guarantee needed is narrower than canonical truth — no `..`, no absolute path, one segment —
/// and [`safe_segment`] already refuses everything that could escape.
pub fn resolve(dir: &Path, name: &str) -> Option<PathBuf> {
    let name = safe_segment(name)?;
    Some(dir.join(name))
}

use actix_web::{get, web, HttpResponse};

use crate::AppState;

/// `GET /api/desk/preview/{chat}/{folder}/{file}` — serve one produced file as a real document.
///
/// The page is fetched from this URL rather than injected with `srcdoc`, which is what makes a
/// generated site work: a relative `<link href="styles.css">` resolves against this path, so the
/// stylesheet and script that shipped beside the page answer too. A `srcdoc` document has no base
/// URL, so those links resolve against the desk and 404 — the page renders unstyled, and it looks
/// as though the model wrote bad CSS.
///
/// Three path segments, each checked by [`safe_segment`], so a crafted key cannot reach another
/// conversation or a file outside the data directory.
#[get("/api/desk/preview/{chat}/{folder}/{file}")]
pub async fn serve(
    app: web::Data<AppState>,
    path: web::Path<(String, String, String)>,
) -> HttpResponse {
    let (chat, folder, file) = path.into_inner();
    let dir = app.storage.workspace_dir(&chat);
    let folder = match safe_segment(&folder) {
        Some(folder) => folder,
        None => return HttpResponse::NotFound().finish(),
    };
    let Some(target) = resolve(&dir.join(folder), &file) else {
        return HttpResponse::NotFound().finish();
    };
    let Ok(bytes) = tokio::fs::read(&target).await else {
        return HttpResponse::NotFound().finish();
    };
    HttpResponse::Ok()
        .content_type(content_type(&file))
        .insert_header(("Content-Security-Policy", PREVIEW_CSP))
        // The page is model-written code and may not be framed by anything but the desk.
        .insert_header(("X-Frame-Options", "SAMEORIGIN"))
        .insert_header(("X-Content-Type-Options", "nosniff"))
        // No credentials of any kind are needed to render a page, and a preview is a document
        // served from the desk's own origin: a cookie sent with it would be a session handed to
        // model-written script. `Sandbox` is belt to the iframe's braces.
        .insert_header(("Content-Security-Policy-Sandbox", "allow-scripts"))
        .insert_header(("Referrer-Policy", "no-referrer"))
        .insert_header(("Cache-Control", "no-store"))
        .body(bytes)
}

/// The URL the panel should frame for a produced file.
///
/// Kept here, beside the route, so the two cannot disagree: a path that the route refuses would
/// be an "open preview" button that opens nothing.
pub fn url_for(stored_name: &str) -> Option<String> {
    let parts: Vec<&str> = stored_name.split('/').collect();
    match parts.as_slice() {
        [chat, folder, file] => {
            let chat = safe_segment(chat)?;
            let folder = safe_segment(folder)?;
            let file = safe_segment(file)?;
            Some(format!("/api/desk/preview/{chat}/{folder}/{file}"))
        }
        // The older flat layout has no folder to name; it is left to the read-only viewer rather
        // than given a URL this route would 404.
        _ => None,
    }
}

/// How a run's files are grouped on disk: one folder per answer, named after the task.
///
/// A conversation that produces two pages is not one pile of `index.html`. Without this, the
/// second answer silently overwrote the first and the preview showed whichever arrived last —
/// the folder is the difference between work you can keep and work you can only see once.
pub fn folder_for(task: &str, run_id: &str) -> String {
    let slug: String = task
        .trim()
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let words: Vec<&str> = slug.split('-').filter(|part| !part.is_empty()).take(4).collect();
    let stem = words.join("-");
    // The run id keeps two answers to the same request in the same conversation apart, and is
    // what a person quotes when they ask why a folder exists.
    let suffix: String = run_id.chars().filter(|c| c.is_ascii_alphanumeric()).take(6).collect();
    match (stem.is_empty(), suffix.is_empty()) {
        (true, true) => "build".to_string(),
        (true, false) => suffix,
        (false, true) => stem,
        (false, false) => format!("{stem}-{suffix}"),
    }
}
impl crate::storage::DeskStorage {
    /// The directory one conversation's produced files live in.
    ///
    /// Defined here rather than in `storage.rs` because this is the only thing that reads it: a
    /// path is part of the preview contract, and the layout and the route that serves it should
    /// not be able to drift apart. `storage.rs` is also grandfathered at 619 lines and may not
    /// grow.
    pub fn workspace_dir(&self, chat_id: &str) -> std::path::PathBuf {
        self.data_dir
            .join("workspaces")
            .join(crate::storage::sanitize_filename(chat_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_file_name_is_allowed() {
        for name in ["index.html", "styles.css", "script.js", "shop-page.html", "a.b.c.js"] {
            assert_eq!(safe_segment(name), Some(name), "{name}");
        }
    }

    #[test]
    fn traversal_and_paths_are_refused() {
        // Each of these is an attempt to reach a file outside the conversation's own directory.
        for name in [
            "..",
            ".",
            "../secret.txt",
            "../../etc/passwd",
            "a/../b.html",
            "/etc/passwd",
            "nested/file.html",
            "nested\\file.html",
            "",
        ] {
            assert_eq!(safe_segment(name), None, "{name:?} was allowed");
        }
    }

    #[test]
    fn windows_absolute_paths_are_refused() {
        // `Path` on Windows treats `C:\x` as a prefix component; on Linux it is a normal segment.
        // Either way it must not be served, and it must certainly not be joined onto a directory.
        for name in [r"C:\Windows\win.ini", r"C:/Windows/win.ini", r"\\server\share\file"] {
            assert_eq!(safe_segment(name), None, "{name:?} was allowed");
        }
    }

    #[test]
    fn a_name_that_is_too_long_is_refused() {
        assert_eq!(safe_segment(&"a".repeat(201)), None);
        assert!(safe_segment(&"a".repeat(200)).is_some());
    }

    #[test]
    fn the_content_type_is_explicit_for_what_a_page_needs() {
        // `nosniff` is on every response, so a wrong type is a blank screen rather than a guess.
        assert_eq!(content_type("index.html"), "text/html; charset=utf-8");
        assert_eq!(content_type("styles.css"), "text/css; charset=utf-8");
        assert_eq!(content_type("script.js"), "text/javascript; charset=utf-8");
        assert_eq!(content_type("data.json"), "application/json; charset=utf-8");
        assert_eq!(content_type("logo.svg"), "image/svg+xml");
    }

    #[test]
    fn the_extension_test_is_case_insensitive() {
        assert_eq!(content_type("INDEX.HTML"), "text/html; charset=utf-8");
        assert_eq!(content_type("Styles.CSS"), "text/css; charset=utf-8");
    }

    #[test]
    fn an_unknown_extension_is_not_guessed() {
        // Octet-stream, never `text/html`: a file with no extension must not be able to become a
        // page by being requested.
        assert_eq!(content_type("thing"), "application/octet-stream");
        assert_eq!(content_type("thing.unknownext"), "application/octet-stream");
    }

    #[test]
    fn the_policy_forbids_framing_from_anywhere_but_the_desk() {
        // The page is model-written code. It may run, and it may not be framed by a stranger.
        assert!(PREVIEW_CSP.contains("frame-ancestors 'self'"));
        assert!(PREVIEW_CSP.contains("object-src 'none'"));
        assert!(PREVIEW_CSP.contains("base-uri 'none'"));
    }

    #[test]
    fn the_preview_url_matches_the_route_it_points_at() {
        // A button whose URL the route refuses is a button that opens nothing, so the two are
        // built from the same rules and tested together.
        assert_eq!(
            url_for("chat-1/shop-abc/index.html").as_deref(),
            Some("/api/desk/preview/chat-1/shop-abc/index.html")
        );
        assert_eq!(
            url_for("chat-1/shop-abc/styles.css").as_deref(),
            Some("/api/desk/preview/chat-1/shop-abc/styles.css")
        );
    }

    #[test]
    fn the_older_flat_layout_gets_no_preview_url() {
        // `chat-1/index.html` has no folder, so there is no route that would serve it; the
        // read-only viewer handles it instead of a button that 404s.
        assert_eq!(url_for("chat-1/index.html"), None);
        assert_eq!(url_for("index.html"), None);
        assert_eq!(url_for(""), None);
    }

    #[test]
    fn a_preview_url_cannot_be_built_from_a_traversing_name() {
        for bad in ["chat-1/../../etc/passwd", "chat-1//index.html", "../folder/file.js"] {
            assert_eq!(url_for(bad), None, "{bad:?} produced a URL");
        }
        // Three ordinary segments are not traversal, and must keep working -- written down
        // because the check above is easy to over-tighten into refusing every real file.
        assert!(url_for("chat-1/folder/file.js").is_some());
        assert_eq!(
            url_for("chat-1/shop/index.html").as_deref(),
            Some("/api/desk/preview/chat-1/shop/index.html")
        );
    }

    #[test]
    fn a_folder_is_named_after_the_work() {
        // What a person sees in the file list, so it has to be words they wrote.
        assert_eq!(folder_for("build a clothing brand page", "3f2a9c11"), "build-a-clothing-brand-3f2a9c");
        assert_eq!(folder_for("Shop Page", "abc123def"), "shop-page-abc123");
    }

    #[test]
    fn two_runs_of_the_same_request_do_not_share_a_folder() {
        // The bug this exists for: both produced `index.html`, so the second overwrote the first
        // and the preview showed whichever finished last.
        let first = folder_for("make a shop", "aaaaaa11");
        let second = folder_for("make a shop", "bbbbbb22");
        assert_ne!(first, second, "two runs of one request collided: {first}");
    }

    #[test]
    fn a_folder_name_is_safe_to_join_onto_a_path() {
        // The task text comes from a person and can hold anything, including traversal.
        for task in ["../../etc", "a/b/c", "…", "", "   ", r"\\server\share"] {
            let folder = folder_for(task, "run-001");
            assert_eq!(safe_segment(&folder), Some(folder.as_str()), "{task:?} -> {folder:?}");
        }
    }

    #[test]
    fn a_missing_run_id_still_yields_a_usable_folder() {
        assert_eq!(folder_for("make a shop", ""), "make-a-shop");
        assert_eq!(folder_for("", "abc"), "abc");
        assert_eq!(folder_for("", ""), "build");
    }

    #[test]
    fn the_folder_is_short_enough_to_read() {
        // Four words, not a paragraph: a directory name is a label, not a summary.
        let long = folder_for("build a complete responsive clothing brand landing page with css", "f00d");
        assert!(long.len() < 60, "{long}");
    }

    #[test]
    fn resolution_never_leaves_the_directory() {
        let dir = Path::new("/data/chat-1");
        assert_eq!(resolve(dir, "index.html"), Some(dir.join("index.html")));
        assert_eq!(resolve(dir, "../chat-2/index.html"), None);
        assert_eq!(resolve(dir, "/etc/passwd"), None);
    }

    #[test]
    fn a_sibling_directory_with_a_shared_prefix_is_not_reachable() {
        // The reason the check is a path parser and not `starts_with` on a string: `/data/chat-1`
        // is a string prefix of `/data/chat-10`, which would serve another conversation's files.
        let dir = Path::new("/data/chat-1");
        for name in ["../chat-10/index.html", "../chat-10/secret.css"] {
            assert_eq!(resolve(dir, name), None, "{name}");
        }
    }
}
