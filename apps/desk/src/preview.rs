//! Serving a produced page so that it actually runs: assets, links, and settings.
//!
//! A preview that renders HTML as a string is a picture of a page, not a page. Three things must
//! be true before a generated site works in the panel:
//!
//! - **Its own files answer at their own paths.** A page served from a `srcdoc` attribute has no
//!   base URL, so `<link href="styles.css">` resolves against the *desk's* origin and 404s. The
//!   page renders unstyled, which reads as "the model wrote bad CSS".
//! - **The conversation cannot be reached from it.** The preview runs model-written script: it is
//!   framed without `allow-same-origin` and carries a sandbox, so it reaches nothing of the desk's
//!   session — not its cookies, not its `/api/desk/...`.
//! - **A page that loads its own stylesheet also wants a library**, so the response says which
//!   hosts are allowed instead of forbidding everything and blaming the author.
//!
//! Nothing here invents a path: a file outside the conversation's own directory is not served,
//! compared with [`Path`] rather than a string prefix (`/data/chat-1` prefixes `/data/chat-10`).

use std::path::{Component, Path, PathBuf};

/// The one script the desk itself may load from the network: Mermaid, pinned.
///
/// Embedded into every page it would add 2.5 MB to a conversation that contains no diagram, so it
/// is served from here and fetched by the browser only when a reader presses Draw. It is the same
/// bytes as the pinned npm release, vendored in `src/vendor/` beside the Markdown parser.
pub const MERMAID_PATH: &str = "/api/desk/vendor/mermaid-11.4.1.min.js";

/// The vendored library, embedded at build time.
pub const MERMAID_SOURCE: &str = include_str!("vendor/mermaid-11.4.1.min.js");

/// Hosts a previewed page may load from. Named rather than `https:`: a generated page told it may
/// call any host will call any host. `preview_policy_tests` checks the prompt agrees.
pub const CDN_ALLOWLIST: &[&str] = &[
    "https://cdn.tailwindcss.com",
    "https://cdn.jsdelivr.net",
    "https://unpkg.com",
];

/// `GET /api/desk/vendor/mermaid-11.4.1.min.js` — the diagram library, fetched on demand.
///
/// Public and unauthenticated on purpose: it is a pinned third-party file with no relation to any
/// conversation, and a cacheable one saves every reader a download. It is not a door into anything:
/// the path is a constant, so there is no segment to craft.
#[get("/api/desk/vendor/mermaid-11.4.1.min.js")]
pub async fn serve_mermaid() -> HttpResponse {
    HttpResponse::Ok()
        .content_type("text/javascript; charset=utf-8")
        .insert_header(("X-Content-Type-Options", "nosniff"))
        // Pinned by path, so the bytes for that path never change: a year is honest.
        .insert_header(("Cache-Control", "public, max-age=31536000, immutable"))
        .body(MERMAID_SOURCE)
}

/// The policy, assembled from the list so the two cannot disagree.
pub fn preview_csp() -> String {
    let hosts = CDN_ALLOWLIST.join(" ");
    format!(
        "default-src 'self' 'unsafe-inline' 'unsafe-eval' data: blob: {hosts}; \
         script-src 'self' 'unsafe-inline' 'unsafe-eval' {hosts}; \
         style-src 'self' 'unsafe-inline' {hosts}; img-src 'self' data: blob:; \
         font-src 'self' data:; connect-src 'none'; frame-ancestors 'self'; \
         base-uri 'none'; form-action 'none'; object-src 'none'"
    )
}

/// A file name is a name, not a route: one segment, no traversal, no absolute path.
///
/// The generated file names this serves have already been through `sanitize_filename`, but this
/// endpoint is a public door and does not get to assume its caller came through that one.
pub fn safe_segment(name: &str) -> Option<&str> {
    if name.is_empty() || name.len() > 200 {
        return None;
    }
    // Both separators are refused on every platform, and so is a Windows drive or UNC prefix.
    // `Path::components` alone is not enough: on Unix `nested\\file.html` is one ordinary segment
    // and on Windows it is two, so the same input would pass one build and escape the other.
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

/// The `Content-Type` for a produced file, from its extension. Always explicit: `nosniff` is set
/// on every response, and a previewed page whose script arrives as `text/plain` is a blank screen.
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
/// it returns a verbatim path (`\\?\C:\…`) that does not compare equal to the one built here.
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
/// stylesheet and script that shipped beside the page answer too. Three path segments, each
/// checked by [`safe_segment`], so a crafted key cannot reach another conversation or a file
/// outside the data directory.
#[get("/api/desk/preview/{chat}/{folder}/{file}")]
pub async fn serve(
    app: web::Data<AppState>,
    path: web::Path<(String, String, String)>,
) -> HttpResponse {
    let (chat, folder, file) = path.into_inner();
    serve_file(&app, &chat, Some(&folder), &file).await
}

/// `GET /api/desk/preview/{chat}/{file}` — the same thing, for the older flat layout.
///
/// For one release, a conversation's files lived directly in `workspaces/<chat>/`: no project
/// folder, and therefore no path the panel could frame. Those answers are still on disk and the
/// Files tab still lists them, so opening one fell through to the source viewer -- a page shown as
/// text, which is the complaint this whole change exists to answer, arriving from an old file.
/// Two segments cannot be confused with three, so the routes do not overlap.
#[get("/api/desk/preview/{chat}/{file}")]
pub async fn serve_flat(
    app: web::Data<AppState>,
    path: web::Path<(String, String)>,
) -> HttpResponse {
    let (chat, file) = path.into_inner();
    serve_file(&app, &chat, None, &file).await
}

/// The body of both routes, and the only place a produced file is read for the browser.
async fn serve_file(app: &AppState, chat: &str, folder: Option<&str>, file: &str) -> HttpResponse {
    // Every segment, including the chat, goes through the same check: the chat id is a directory
    // name on disk, so a crafted one must not be able to walk out of the workspaces root.
    let (Some(chat), Some(file)) = (safe_segment(chat), safe_segment(file)) else {
        return HttpResponse::NotFound().finish();
    };
    let dir = app.storage.workspace_dir(chat);
    let dir = match folder.map(safe_segment) {
        None => dir,
        Some(Some(folder)) => dir.join(folder),
        Some(None) => return HttpResponse::NotFound().finish(),
    };
    let Some(target) = resolve(&dir, file) else {
        return HttpResponse::NotFound().finish();
    };
    let Ok(bytes) = tokio::fs::read(&target).await else {
        return HttpResponse::NotFound().finish();
    };
    HttpResponse::Ok()
        .content_type(content_type(file))
        .insert_header(("Content-Security-Policy", preview_csp()))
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
    let (chat, folder, file) = match parts.as_slice() {
        [chat, folder, file] => (*chat, Some(*folder), *file),
        [chat, file] => (*chat, None, *file),
        _ => return None,
    };
    let chat = safe_segment(chat)?;
    let file = safe_segment(file)?;
    // (`None` is the older flat layout, `workspaces/<chat>/<file>`, which `serve_flat` serves.)
    Some(match folder.map(safe_segment) {
        Some(folder) => format!("/api/desk/preview/{chat}/{}/{file}", folder?),
        None => format!("/api/desk/preview/{chat}/{file}"),
    })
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
    /// The directory one conversation's produced files live in. Defined here, beside the route
    /// that serves it, so the layout and the route cannot drift apart.
    pub fn workspace_dir(&self, chat_id: &str) -> std::path::PathBuf {
        let root = self.data_dir.join("workspaces");
        // A chat id is already a directory name by the time it gets here, but this is the one
        // place that turns it into a path, so it is the right place to make that true.
        match safe_segment(chat_id) {
            Some(chat) => root.join(chat),
            None => root,
        }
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
    fn a_file_from_before_the_folders_still_gets_a_url() {
        // The flat layout has no folder, and it once had no URL either: an old page opened as
        // source, in a panel meant to show it as a page. It keeps its two-segment route.
        assert_eq!(
            url_for("chat-1/index.html").as_deref(),
            Some("/api/desk/preview/chat-1/index.html")
        );
        // Nothing to serve, or too many segments to be either layout.
        assert_eq!(url_for("index.html"), None);
        assert_eq!(url_for(""), None);
        assert_eq!(url_for("a/b/c/d.html"), None);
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

    // What a person sees in the file list, so it has to be words they wrote.
    #[test]
    fn a_folder_is_named_after_the_work() {
        assert_eq!(
            folder_for("build a clothing brand page", "3f2a9c11"),
            "build-a-clothing-brand-3f2a9c"
        );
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
        let long =
            folder_for("build a complete responsive clothing brand landing page with css", "f00d");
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
