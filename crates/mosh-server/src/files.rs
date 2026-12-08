//! Workspace files: extension sniffing and the sample document the UI opens first.

pub fn is_text(n: &str) -> bool {
    let ext = n.rsplit('.').next().unwrap_or("").to_lowercase();
    matches!(
        ext.as_str(),
        "txt" | "md" | "json" | "rs" | "js" | "jsx" | "ts" | "tsx"
            | "html" | "css" | "py" | "toml" | "yaml" | "yml" | "log" | "csv" | "sh"
    )
}

pub fn content_type(n: &str) -> &'static str {
    let ext = n.rsplit('.').next().unwrap_or("").to_lowercase();
    match ext.as_str() {
        "txt" | "md" => "text/plain; charset=utf-8",
        "json" => "application/json",
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" | "jsx" | "ts" | "tsx" => "text/javascript; charset=utf-8",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

const SAMPLE_WELCOME: &str =
    "# Mosh Leader Brain\n\nWelcome to Mosh. Ask the brain anything, or open a file to see it stream word by word.\n";

pub async fn ensure_sample_file(dir: &std::path::Path) {
    let sample = dir.join("welcome.md");
    if !sample.exists() {
        let _ = tokio::fs::write(&sample, SAMPLE_WELCOME).await;
    }
}

