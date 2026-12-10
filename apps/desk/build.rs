use std::{env, fs, process::Command};

/// Read a file whose absence must stop the build, with a message naming the file.
fn must_read(path: &str) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("build script cannot read {path}: {error}"),
    }
}

fn main() {
    println!("cargo:rerun-if-changed=src/ui.rs");
    println!("cargo:rerun-if-changed=src/ui/index.html");
    println!("cargo:rerun-if-changed=src/ui/app.js");
    println!("cargo:rerun-if-changed=src/ui/style.css");
    println!("cargo:rerun-if-changed=src/neon_ui.js");
    println!("cargo:rerun-if-changed=src/wall_ui.js");
    println!("cargo:rerun-if-changed=src/vendor/markdown-it-15.0.3.min.js");
    println!("cargo:rerun-if-changed=src/vendor/mermaid-11.4.1.min.js");
    println!("cargo:rerun-if-changed=src/ui/output.js");
    println!("cargo:rerun-if-changed=src/ui/diagram.js");
    println!("cargo:rerun-if-changed=../../.git/HEAD");
    println!("cargo:rerun-if-changed=../../.git/refs/heads");
    println!("cargo:rerun-if-changed=../../.git/packed-refs");
    println!("cargo:rerun-if-env-changed=MOSH_BUILD_REVISION");

    // Deterministic UI identity, not a security checksum. A changed embedded
    // template produces a different identity even in a source archive without Git.
    let mut source = must_read("src/ui.rs");
    source.extend(must_read("src/ui/index.html"));
    source.extend(must_read("src/ui/app.js"));
    source.extend(must_read("src/ui/style.css"));
    source.extend(must_read("src/vendor/markdown-it-15.0.3.min.js"));
    source.extend(must_read("src/vendor/mermaid-11.4.1.min.js"));
    source.extend(must_read("src/ui/output.js"));
    source.extend(must_read("src/ui/diagram.js"));
    source.extend(must_read("src/neon_ui.js"));
    source.extend(must_read("src/wall_ui.js"));
    let fingerprint = source.iter().fold(0xcbf29ce484222325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
    });
    println!("cargo:rustc-env=MOSH_UI_FINGERPRINT={fingerprint:016x}");

    let revision = env::var("MOSH_BUILD_REVISION")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| {
            Command::new("git")
                .args(["rev-parse", "--short=12", "HEAD"])
                .output()
                .ok()
                .filter(|output| output.status.success())
                .and_then(|output| String::from_utf8(output.stdout).ok())
                .map(|value| value.trim().to_string())
        })
        .unwrap_or_else(|| "source-archive".into());
    // Prevent an invalid environment value from injecting Cargo directives.
    let revision: String = revision.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')).take(64).collect();
    println!("cargo:rustc-env=MOSH_BUILD_REVISION={revision}");
}
