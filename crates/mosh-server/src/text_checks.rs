//! Text statistics, JSON reshaping and Markdown stripping.
//!
//! Split out of `tools.rs`, which had grown past the size ratchet. Same functions and
//! behaviour; the argument helpers and the registry stay in the parent module.

use serde_json::{json, Value};
use super::{arg, need_str, opt_str};

/// 1. Text Stats
pub(crate) fn tool_text_stats(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let words: Vec<&str> = text.split_whitespace().collect();
    let chars = text.chars().count();
    let chars_no_space = text.chars().filter(|c| !c.is_whitespace()).count();
    let lines = if text.is_empty() { 0 } else { text.lines().count() };
    let sentences = text
        .split(['.', '!', '?'])
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .count();
    let reading_min = (words.len() as f64 / 200.0).ceil() as i64;
    Ok(json!({
        "characters": chars,
        "characters_no_space": chars_no_space,
        "words": words.len(),
        "lines": lines,
        "sentences": sentences,
        "reading_time_min": reading_min,
    }))
}

/// 2. JSON Tool
/// 2. JSON Tool
pub(crate) fn tool_json_run(args: &Value) -> Result<Value, String> {
    let mode = opt_str(args, "mode", "pretty");
    let raw = match arg(args, "json") {
        Some(Value::String(s)) => s.clone(),
        Some(v) => return parse_and_apply(v.clone(), &mode, args),
        None => return Err("missing argument: json".to_string()),
    };
    let parsed: Value = serde_json::from_str(&raw).map_err(|e| format!("invalid json: {}", e))?;
    parse_and_apply(parsed, &mode, args)
}

fn parse_and_apply(parsed: Value, mode: &str, args: &Value) -> Result<Value, String> {
    match mode {
        "minify" => serde_json::to_string(&parsed)
            .map(Value::String)
            .map_err(|e| e.to_string()),
        "extract" => {
            let path = opt_str(args, "path", "");
            if path.is_empty() {
                return Ok(parsed);
            }
            let mut cur = &parsed;
            for part in path.split('.') {
                cur = cur
                    .get(part)
                    .ok_or_else(|| format!("path not found: {}", part))?;
            }
            Ok(cur.clone())
        }
        // default: pretty
        _ => serde_json::to_string_pretty(&parsed)
            .map(Value::String)
            .map_err(|e| e.to_string()),
    }
}

/// 3. Markdown Strip
/// 3. Markdown Strip
pub(crate) fn tool_markdown_strip(args: &Value) -> Result<Value, String> {
    let md = need_str(args, "markdown")?;
    let mut headings: Vec<String> = Vec::new();
    let mut out = String::with_capacity(md.len());

    for line in md.lines() {
        let trimmed = line.trim_start();
        // Heading detection.
        if let Some(rest) = trimmed.strip_prefix('#') {
            let level = rest.chars().take_while(|c| *c == '#').count();
            let title = rest.trim_start_matches('#').trim();
            if !title.is_empty() {
                headings.push(format!("{} {}", "#".repeat(level.max(1)), title));
            }
            out.push_str(title);
            out.push('\n');
            continue;
        }
        // Strip inline markdown.
        let cleaned = strip_inline(line);
        out.push_str(&cleaned);
        out.push('\n');
    }

    Ok(json!({ "text": out.trim_end(), "headings": headings }))
}

fn strip_inline(s: &str) -> String {
    // Images ![alt](url) -> alt, Links [text](url) -> text
    let mut r = strip_md_links(s);
    // Bold / italic
    r = r.replace("**", "").replace("__", "");
    r = r.replace(['*', '_'], "");
    // Inline code `code` -> code
    strip_ticks(&r)
}

/// Extract the label from `[text](url)` / `![alt](url)`, dropping the URL.
/// Extract the label from `[text](url)` / `![alt](url)`, dropping the URL.
fn strip_md_links(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let open_len = if s[i..].starts_with("![") {
            2
        } else if s[i..].starts_with('[') {
            1
        } else {
            0
        };
        if open_len > 0 {
            if let Some(close) = s[i + open_len..].find(']') {
                let label_start = i + open_len;
                let label_end = label_start + close;
                let label = &s[label_start..label_end];
                if let Some(paren) = s[label_end + 1..].find('(') {
                    let url_start = label_end + 1 + paren;
                    if let Some(url_end) = s[url_start..].find(')') {
                        out.push_str(label);
                        i = url_start + url_end + 1;
                        continue;
                    }
                }
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn strip_ticks(s: &str) -> String {
    s.replace('`', "")
}

/// 4. Slugify
/// 4. Slugify
pub(crate) fn tool_slugify(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let sep = opt_str(args, "sep", "-");
    let mut out = String::new();
    let mut pending_sep = false;
    for c in text.chars() {
        if c.is_alphanumeric() {
            if pending_sep && !out.is_empty() {
                out.push_str(&sep);
            }
            pending_sep = false;
            for lc in c.to_lowercase() {
                out.push(lc);
            }
        } else {
            pending_sep = true;
        }
    }
    Ok(json!({ "slug": out }))
}

/// 5. Case Convert
/// 5. Case Convert
pub(crate) fn tool_case_convert(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let to = opt_str(args, "to", "camel");
    let words = split_words(&text);
    let result = match to.as_str() {
        "snake" => words.join("_"),
        "kebab" => words.join("-"),
        "title" => words
            .iter()
            .map(|w| capitalize(w))
            .collect::<Vec<_>>()
            .join(" "),
        "upper" => text.to_uppercase(),
        "lower" => text.to_lowercase(),
        // default camel
        _ => to_camel(&words),
    };
    Ok(json!({ "text": result, "case": to }))
}

fn split_words(s: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut cur = String::new();
    for c in s.chars() {
        if c.is_alphanumeric() {
            cur.push(c);
        } else if !cur.is_empty() {
            words.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        words.push(cur);
    }
    words
}

fn capitalize(w: &str) -> String {
    let mut c = w.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + &c.as_str().to_lowercase(),
        None => String::new(),
    }
}

fn to_camel(words: &[String]) -> String {
    if words.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    for (i, w) in words.iter().enumerate() {
        if i == 0 {
            out.push_str(&w.to_lowercase());
        } else {
            out.push_str(&capitalize(w));
        }
    }
    out
}

/// 6. Base64 Codec
/// 6. Base64 Codec
pub(crate) fn tool_base64(args: &Value) -> Result<Value, String> {
    let data = need_str(args, "data")?;
    let mode = opt_str(args, "mode", "encode");
    let result = match mode.as_str() {
        "decode" => {
            let bytes = b64_decode(&data)?;
            String::from_utf8(bytes).map_err(|e| format!("invalid utf-8 after decode: {}", e))?
        }
        _ => b64_encode(data.as_bytes()),
    };
    Ok(json!({ "mode": mode, "result": result }))
}

fn b64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(n >> 18) as usize & 63] as char);
        out.push(TABLE[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(n >> 6) as usize & 63] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[n as usize & 63] as char);
        } else {
            out.push('=');
        }
    }
    out
}

fn b64_decode(input: &str) -> Result<Vec<u8>, String> {
    fn val(c: u8) -> Option<u32> {
        match c {
            b'A'..=b'Z' => Some((c - b'A') as u32),
            b'a'..=b'z' => Some((c - b'a' + 26) as u32),
            b'0'..=b'9' => Some((c - b'0' + 52) as u32),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let bytes: Vec<u8> = input.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.len() % 4 != 0 {
        return Err("invalid base64: length must be a multiple of 4".to_string());
    }
    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for chunk in bytes.chunks(4) {
        let v0 = val(chunk[0]).ok_or("invalid base64 character")?;
        let v1 = val(chunk[1]).ok_or("invalid base64 character")?;
        let v2 = chunk.get(2).and_then(|&c| val(c)).unwrap_or(0);
        let v3 = chunk.get(3).and_then(|&c| val(c)).unwrap_or(0);
        let n = (v0 << 18) | (v1 << 12) | (v2 << 6) | v3;
        out.push((n >> 16) as u8);
        if chunk.get(2).is_some_and(|&b| b != b'=') {
            out.push((n >> 8) as u8);
        }
        if chunk.get(3).is_some_and(|&b| b != b'=') {
            out.push(n as u8);
        }
    }
    Ok(out)
}

/// 7. URL Codec
/// 7. URL Codec
pub(crate) fn tool_url(args: &Value) -> Result<Value, String> {
    let data = need_str(args, "data")?;
    let mode = opt_str(args, "mode", "encode");
    let result = match mode.as_str() {
        "decode" => url_decode(&data)?,
        _ => url_encode(&data),
    };
    Ok(json!({ "mode": mode, "result": result }))
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

fn url_decode(s: &str) -> Result<String, String> {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' => {
                if i + 2 >= bytes.len() {
                    return Err("invalid percent encoding".to_string());
                }
                let h = (bytes[i + 1] as char)
                    .to_digit(16)
                    .ok_or("bad hex digit")?;
                let l = (bytes[i + 2] as char)
                    .to_digit(16)
                    .ok_or("bad hex digit")?;
                out.push((h * 16 + l) as u8);
                i += 3;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8(out).map_err(|e| e.to_string())
}

/// 8. Word Frequency
