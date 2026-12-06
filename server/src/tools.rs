//! Mosh — Tool Ecosystem.
//!
//! Reusable capabilities shared across the agent workforce through a central
//! registry. Each tool has an id, name, description, a category, a parameter
//! list, and a handler that takes a JSON object of arguments and returns a
//! JSON result.
//!
//! These tools are invoked over the API:
//!   - `GET  /api/tools`          — list all registered tools
//!   - `POST /api/tools/{id}`     — invoke a tool with arguments
//!   - `/api/status` / `/api/agents/status` report the tool count.
//!
//! The first ten tools cover text, JSON, Markdown, encoding and generation
//! utilities that any Mosh agent can call.

use serde_json::{json, Map, Value};

/// A single tool parameter description.
pub struct ToolParam {
    pub name: &'static str,
    pub kind: &'static str,
    pub required: bool,
    pub description: &'static str,
}

/// A registered, reusable tool.
pub struct Tool {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: &'static str,
    pub params: &'static [ToolParam],
    pub run: fn(&Value) -> Result<Value, String>,
}

/// The central registry of Mosh tools.
pub fn registry() -> Vec<Tool> {
    vec![
        Tool {
            id: "text_stats",
            name: "Text Stats",
            description: "Count characters, words, lines, sentences and estimated reading time of a text.",
            category: "Text",
            params: &[ToolParam {
                name: "text",
                kind: "string",
                required: true,
                description: "The text to analyse.",
            }],
            run: tool_text_stats,
        },
        Tool {
            id: "json_tool",
            name: "JSON Tool",
            description: "Parse, pretty-print, minify or query JSON by dot-path.",
            category: "Data",
            params: &[
                ToolParam {
                    name: "json",
                    kind: "string|object",
                    required: true,
                    description: "The JSON value (as a string or object).",
                },
                ToolParam {
                    name: "mode",
                    kind: "string",
                    required: false,
                    description: "pretty | minify | extract (default pretty).",
                },
                ToolParam {
                    name: "path",
                    kind: "string",
                    required: false,
                    description: "Dot-path to extract when mode is extract (e.g. user.name).",
                },
            ],
            run: tool_json,
        },
        Tool {
            id: "markdown_strip",
            name: "Markdown Strip",
            description: "Convert Markdown to plain text and extract its headings.",
            category: "Text",
            params: &[ToolParam {
                name: "markdown",
                kind: "string",
                required: true,
                description: "The Markdown source.",
            }],
            run: tool_markdown_strip,
        },
        Tool {
            id: "slugify",
            name: "Slugify",
            description: "Turn arbitrary text into a URL-safe slug.",
            category: "Text",
            params: &[
                ToolParam {
                    name: "text",
                    kind: "string",
                    required: true,
                    description: "The text to slugify.",
                },
                ToolParam {
                    name: "sep",
                    kind: "string",
                    required: false,
                    description: "Separator between words (default '-').",
                },
            ],
            run: tool_slugify,
        },
        Tool {
            id: "case_convert",
            name: "Case Convert",
            description: "Convert text to camelCase, snake_case, kebab-case, Title Case, UPPER or lower.",
            category: "Text",
            params: &[
                ToolParam {
                    name: "text",
                    kind: "string",
                    required: true,
                    description: "The text to convert.",
                },
                ToolParam {
                    name: "to",
                    kind: "string",
                    required: false,
                    description: "camel | snake | kebab | title | upper | lower (default camel).",
                },
            ],
            run: tool_case_convert,
        },
        Tool {
            id: "base64_codec",
            name: "Base64 Codec",
            description: "Encode or decode Base64 data.",
            category: "Encoding",
            params: &[
                ToolParam {
                    name: "data",
                    kind: "string",
                    required: true,
                    description: "The data to encode or decode.",
                },
                ToolParam {
                    name: "mode",
                    kind: "string",
                    required: false,
                    description: "encode | decode (default encode).",
                },
            ],
            run: tool_base64,
        },
        Tool {
            id: "url_codec",
            name: "URL Codec",
            description: "Percent-encode or decode URLs / URL components.",
            category: "Encoding",
            params: &[
                ToolParam {
                    name: "data",
                    kind: "string",
                    required: true,
                    description: "The URL or component to encode or decode.",
                },
                ToolParam {
                    name: "mode",
                    kind: "string",
                    required: false,
                    description: "encode | decode (default encode).",
                },
            ],
            run: tool_url,
        },
        Tool {
            id: "word_freq",
            name: "Word Frequency",
            description: "Rank the most frequent words in a text.",
            category: "Text",
            params: &[
                ToolParam {
                    name: "text",
                    kind: "string",
                    required: true,
                    description: "The text to analyse.",
                },
                ToolParam {
                    name: "top",
                    kind: "number",
                    required: false,
                    description: "How many words to return (default 10).",
                },
            ],
            run: tool_word_freq,
        },
        Tool {
            id: "text_diff",
            name: "Text Diff",
            description: "Compare two texts and report common, added and removed lines.",
            category: "Text",
            params: &[
                ToolParam {
                    name: "a",
                    kind: "string",
                    required: true,
                    description: "First text.",
                },
                ToolParam {
                    name: "b",
                    kind: "string",
                    required: true,
                    description: "Second text.",
                },
            ],
            run: tool_text_diff,
        },
        Tool {
            id: "random_gen",
            name: "Random Gen",
            description: "Generate a UUID, random string, random number, or pick from a list.",
            category: "Generation",
            params: &[
                ToolParam {
                    name: "kind",
                    kind: "string",
                    required: true,
                    description: "uuid | string | number | choice.",
                },
                ToolParam {
                    name: "length",
                    kind: "number",
                    required: false,
                    description: "Length for string / range-max for number (default 16 / 100).",
                },
                ToolParam {
                    name: "choices",
                    kind: "array",
                    required: false,
                    description: "List of options when kind is choice.",
                },
            ],
            run: tool_random_gen,
        },
    ]
}

/// Look up a tool by id.
pub fn get(id: &str) -> Option<&'static Tool> {
    registry()
        .into_iter()
        .find(|t| t.id == id)
}

/// Invoke a tool by id with a JSON argument object.
pub fn invoke(id: &str, args: &Value) -> Result<Value, String> {
    let tool = get(id).ok_or_else(|| format!("unknown tool: {}", id))?;
    (tool.run)(args)
}

/// Serialise a tool for the API listing.
pub fn tool_json(t: &Tool) -> Value {
    json!({
        "id": t.id,
        "name": t.name,
        "description": t.description,
        "category": t.category,
        "params": t.params.iter().map(|p| json!({
            "name": p.name,
            "kind": p.kind,
            "required": p.required,
            "description": p.description,
        })).collect::<Vec<_>>(),
    })
}

// ---------------------------------------------------------------------------
// Tool handlers
// ---------------------------------------------------------------------------

fn arg<'a>(args: &'a Value, key: &str) -> Option<&'a Value> {
    args.get(key)
}

fn need_str(args: &Value, key: &str) -> Result<String, String> {
    arg(args, key)
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .ok_or_else(|| format!("missing or invalid string argument: {}", key))
}

fn opt_str(args: &Value, key: &str, default: &str) -> String {
    arg(args, key)
        .and_then(|v| v.as_str().map(|s| s.to_string()))
        .unwrap_or_else(|| default.to_string())
}

fn opt_num(args: &Value, key: &str, default: i64) -> i64 {
    arg(args, key)
        .and_then(|v| v.as_i64())
        .unwrap_or(default)
}

/// 1. Text Stats
fn tool_text_stats(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let words: Vec<&str> = text.split_whitespace().collect();
    let chars = text.chars().count();
    let chars_no_space = text.chars().filter(|c| !c.is_whitespace()).count();
    let lines = if text.is_empty() { 0 } else { text.lines().count() };
    let sentences = text
        .split(|c: char| matches!(c, '.' | '!' | '?'))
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
fn tool_json(args: &Value) -> Result<Value, String> {
    let mode = opt_str(args, "mode", "pretty");
    let raw = match arg(args, "json") {
        Some(Value::String(s)) => s.clone(),
        Some(v) => return parse_and_apply(v, &mode, args),
        None => return Err("missing argument: json".to_string()),
    };
    let parsed: Value = serde_json::from_str(&raw).map_err(|e| format!("invalid json: {}", e))?;
    parse_and_apply(parsed, &mode, args)
}

fn parse_and_apply(parsed: Value, mode: &str, args: &Value) -> Result<Value, String> {
    match mode {
        "minify" => Ok(serde_json::to_string(&parsed)
            .map(|s| Value::String(s))
            .map_err(|e| e.to_string())?),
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
        _ => Ok(serde_json::to_string_pretty(&parsed)
            .map(|s| Value::String(s))
            .map_err(|e| e.to_string())?),
    }
}

/// 3. Markdown Strip
fn tool_markdown_strip(args: &Value) -> Result<Value, String> {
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
    r = r.replace('*', "").replace('_', "");
    // Inline code `code` -> code
    strip_ticks(&r)
}

/// Extract the label from `[text](url)` / `![alt](url)`, dropping the URL.
fn strip_md_links(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        let open_len = if s[i..].starts_with("![") {
            2
        } else if s[i..].starts_with("[") {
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
    let mut out = String::new();
    let mut in_tick = false;
    for c in s.chars() {
        if c == '`' {
            in_tick = !in_tick;
        } else if in_tick {
            out.push(c);
        } else {
            out.push(c);
        }
    }
    out
}

/// 4. Slugify
fn tool_slugify(args: &Value) -> Result<Value, String> {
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
fn tool_case_convert(args: &Value) -> Result<Value, String> {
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
fn tool_base64(args: &Value) -> Result<Value, String> {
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
        if chunk.get(2).is_some() && chunk[2] != b'=' {
            out.push((n >> 8) as u8);
        }
        if chunk.get(3).is_some() && chunk[3] != b'=' {
            out.push(n as u8);
        }
    }
    Ok(out)
}

/// 7. URL Codec
fn tool_url(args: &Value) -> Result<Value, String> {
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
fn tool_word_freq(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let top = opt_num(args, "top", 10).max(1) as usize;
    let mut map = Map::new();
    for w in text
        .split(|c: char| !c.is_alphanumeric())
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty())
    {
        *map.entry(w.clone()).or_insert(0u64) += 1;
    }
    let mut entries: Vec<(String, u64)> = map.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let words: Vec<Value> = entries
        .into_iter()
        .take(top)
        .map(|(word, count)| json!({ "word": word, "count": count }))
        .collect();
    Ok(json!({ "words": words, "unique": words.len() }))
}

/// 9. Text Diff
fn tool_text_diff(args: &Value) -> Result<Value, String> {
    let a = need_str(args, "a")?;
    let b = need_str(args, "b")?;
    let a_lines: Vec<&str> = a.lines().collect();
    let b_lines: Vec<&str> = b.lines().collect();
    let b_set: std::collections::HashSet<&str> = b_lines.iter().copied().collect();
    let a_set: std::collections::HashSet<&str> = a_lines.iter().copied().collect();
    let common: Vec<String> = a_lines
        .iter()
        .filter(|l| b_set.contains(*l))
        .map(|s| s.to_string())
        .collect();
    let removed: Vec<String> = a_lines
        .iter()
        .filter(|l| !b_set.contains(*l))
        .map(|s| s.to_string())
        .collect();
    let added: Vec<String> = b_lines
        .iter()
        .filter(|l| !a_set.contains(*l))
        .map(|s| s.to_string())
        .collect();
    Ok(json!({
        "a_lines": a_lines.len(),
        "b_lines": b_lines.len(),
        "common": common,
        "added": added,
        "removed": removed,
    }))
}

/// 10. Random Gen
fn tool_random_gen(args: &Value) -> Result<Value, String> {
    let kind = opt_str(args, "kind", "uuid");
    let mut state = lcg_seed();
    let result = match kind.as_str() {
        "uuid" => uuid::Uuid::new_v4().to_string(),
        "number" => {
            let max = opt_num(args, "length", 100).max(1);
            (rand_u64(&mut state) % (max as u64)) as i64
        }
        "choice" => {
            let choices = arg(args, "choices")
                .and_then(|v| v.as_array())
                .ok_or("missing argument: choices")?;
            if choices.is_empty() {
                return Err("choice list is empty".to_string());
            }
            let idx = (rand_u64(&mut state) as usize) % choices.len();
            choices[idx].clone()
        }
        "string" => {
            let len = opt_num(args, "length", 16).clamp(1, 1024) as usize;
            let charset: Vec<char> =
                "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789".chars().collect();
            (0..len)
                .map(|_| {
                    let idx = (rand_u64(&mut state) as usize) % charset.len();
                    charset[idx]
                })
                .collect::<String>()
        }
        other => return Err(format!("unknown kind: {}", other)),
    };
    Ok(json!({ "kind": kind, "result": result }))
}

fn lcg_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e37_79b9_7f4a_7c15)
        ^ (std::process::id() as u64).rotate_left(16)
}

fn rand_u64(state: &mut u64) -> u64 {
    // xorshift64*
    *state ^= *state >> 12;
    *state ^= *state << 25;
    *state ^= *state >> 27;
    state.wrapping_mul(0x2545_f491_4f6c_dd1d)
}
