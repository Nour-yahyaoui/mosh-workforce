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
            run: tool_json_run,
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
        Tool {
            id: "count_occurrences",
            name: "Count Occurrences",
            description: "Count how many times a substring appears in a text.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text to search." },
                ToolParam { name: "substring", kind: "string", required: true, description: "The substring to count." },
            ],
            run: tool_count_occurrences,
        },
        Tool {
            id: "reverse_text",
            name: "Reverse Text",
            description: "Reverse a string, character-safe (handles unicode).",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to reverse." }],
            run: tool_reverse_text,
        },
        Tool {
            id: "sort_lines",
            name: "Sort Lines",
            description: "Sort the lines of a text ascending or descending.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text (one line per row)." },
                ToolParam { name: "order", kind: "string", required: false, description: "asc | desc (default asc)." },
            ],
            run: tool_sort_lines,
        },
        Tool {
            id: "dedupe_lines",
            name: "Dedupe Lines",
            description: "Remove duplicate lines while preserving first-seen order.",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text (one line per row)." }],
            run: tool_dedupe_lines,
        },
        Tool {
            id: "extract_emails",
            name: "Extract Emails",
            description: "Extract email addresses from a text.",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to scan." }],
            run: tool_extract_emails,
        },
        Tool {
            id: "extract_urls",
            name: "Extract URLs",
            description: "Extract http(s) URLs from a text.",
            category: "Web",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to scan." }],
            run: tool_extract_urls,
        },
        Tool {
            id: "head_tail",
            name: "Head / Tail",
            description: "Get the first and last N lines of a text.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text." },
                ToolParam { name: "n", kind: "number", required: false, description: "Number of lines from each end (default 3)." },
            ],
            run: tool_head_tail,
        },
        Tool {
            id: "number_format",
            name: "Number Format",
            description: "Format a number with fixed decimals and thousands separators.",
            category: "Data",
            params: &[
                ToolParam { name: "number", kind: "number", required: true, description: "The number to format." },
                ToolParam { name: "decimals", kind: "number", required: false, description: "Decimal places (default 2)." },
            ],
            run: tool_number_format,
        },
        Tool {
            id: "timestamp_now",
            name: "Timestamp Now",
            description: "Return the current unix timestamp and ISO 8601 (UTC) string.",
            category: "Time",
            params: &[],
            run: tool_timestamp_now,
        },
        Tool {
            id: "date_format",
            description: "Convert a unix timestamp (seconds) to an ISO 8601 (UTC) string.",
            name: "Date Format",
            category: "Time",
            params: &[ToolParam { name: "timestamp", kind: "number", required: true, description: "Unix timestamp in seconds." }],
            run: tool_date_format,
        },
        Tool {
            id: "hash_tool",
            name: "SHA-256 Hash",
            description: "Compute the SHA-256 hash of a string (hex output).",
            category: "Encoding",
            params: &[ToolParam { name: "data", kind: "string", required: true, description: "The data to hash." }],
            run: tool_hash,
        },
        Tool {
            id: "lorem_ipsum",
            name: "Lorem Ipsum",
            description: "Generate Lorem Ipsum placeholder text.",
            category: "Generation",
            params: &[
                ToolParam { name: "sentences", kind: "number", required: false, description: "Number of sentences (default 5)." },
            ],
            run: tool_lorem_ipsum,
        },
        Tool {
            id: "password_gen",
            name: "Password Gen",
            description: "Generate a random password of a given length.",
            category: "Generation",
            params: &[
                ToolParam { name: "length", kind: "number", required: false, description: "Password length (default 16)." },
            ],
            run: tool_password_gen,
        },
        Tool {
            id: "csv_parse",
            name: "CSV Parse",
            description: "Parse CSV text into a JSON array of row objects (uses the header row).",
            category: "Data",
            params: &[ToolParam { name: "csv", kind: "string", required: true, description: "The CSV text." }],
            run: tool_csv_parse,
        },
        Tool {
            id: "json_to_csv",
            name: "JSON to CSV",
            description: "Convert a JSON array of objects into CSV text.",
            category: "Data",
            params: &[ToolParam { name: "json", kind: "array", required: true, description: "The JSON array to convert." }],
            run: tool_json_to_csv,
        },
        Tool {
            id: "text_replace",
            name: "Text Replace",
            description: "Replace all occurrences of a substring in a text.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text." },
                ToolParam { name: "find", kind: "string", required: true, description: "The substring to find." },
                ToolParam { name: "replace", kind: "string", required: true, description: "The replacement." },
            ],
            run: tool_text_replace,
        },
        Tool {
            id: "truncate_text",
            name: "Truncate Text",
            description: "Truncate a text to a maximum number of characters.",
            category: "Text",
            params: &[
                ToolParam { name: "text", kind: "string", required: true, description: "The text." },
                ToolParam { name: "max", kind: "number", required: false, description: "Max characters (default 100)." },
            ],
            run: tool_truncate_text,
        },
        Tool {
            id: "list_ops",
            name: "List Ops",
            description: "Sort, reverse or dedupe a JSON array of values.",
            category: "Data",
            params: &[
                ToolParam { name: "list", kind: "array", required: true, description: "The JSON array." },
                ToolParam { name: "op", kind: "string", required: true, description: "sort | reverse | dedupe." },
            ],
            run: tool_list_ops,
        },
        Tool {
            id: "palindrome_check",
            name: "Palindrome Check",
            description: "Check whether a string is a palindrome (ignoring case/space).",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to check." }],
            run: tool_palindrome_check,
        },
        Tool {
            id: "char_frequency",
            name: "Char Frequency",
            description: "Count the frequency of each character in a text.",
            category: "Text",
            params: &[ToolParam { name: "text", kind: "string", required: true, description: "The text to analyse." }],
            run: tool_char_frequency,
        },
    ]
}

/// Look up a tool by id.
pub fn get(id: &str) -> Option<Tool> {
    registry().into_iter().find(|t| t.id == id)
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
fn tool_json_run(args: &Value) -> Result<Value, String> {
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
    let mut counts: std::collections::HashMap<String, u64> =
        std::collections::HashMap::new();
    for w in text
        .split(|c: char| !c.is_alphanumeric())
        .map(|s| s.to_lowercase())
        .filter(|s| !s.is_empty())
    {
        *counts.entry(w).or_insert(0) += 1;
    }
    let mut entries: Vec<(String, u64)> = counts.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let unique = entries.len();
    let words: Vec<Value> = entries
        .into_iter()
        .take(top)
        .map(|(word, count)| json!({ "word": word, "count": count }))
        .collect();
    Ok(json!({ "words": words, "unique": unique }))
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
        "uuid" => json!(uuid::Uuid::new_v4().to_string()),
        "number" => {
            let max = opt_num(args, "length", 100).max(1);
            json!(((rand_u64(&mut state) % (max as u64)) as i64).to_string())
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
            json!((0..len)
                .map(|_| {
                    let idx = (rand_u64(&mut state) as usize) % charset.len();
                    charset[idx]
                })
                .collect::<String>())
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

// ---------------------------------------------------------------------------
// Batch 2 — 20 more tools (30 total)
// ---------------------------------------------------------------------------

/// 11. Count Occurrences
fn tool_count_occurrences(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let sub = need_str(args, "substring")?;
    let count = if sub.is_empty() {
        0
    } else {
        text.match_indices(&sub).count()
    };
    Ok(json!({ "substring": sub, "count": count }))
}

/// 12. Reverse Text
fn tool_reverse_text(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let reversed: String = text.chars().rev().collect();
    Ok(json!({ "text": reversed }))
}

/// 13. Sort Lines
fn tool_sort_lines(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let order = opt_str(args, "order", "asc");
    let mut lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();
    if order == "desc" {
        lines.sort_by(|a, b| b.cmp(a));
    } else {
        lines.sort();
    }
    Ok(json!({ "order": order, "text": lines.join("\n") }))
}

/// 14. Dedupe Lines
fn tool_dedupe_lines(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let mut seen = std::collections::HashSet::new();
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        if seen.insert(line.to_string()) {
            out.push(line.to_string());
        }
    }
    Ok(json!({ "text": out.join("\n"), "unique_lines": out.len() }))
}

/// 15. Extract Emails
fn tool_extract_emails(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let emails: Vec<String> = text
        .split_whitespace()
        .filter(|tok| {
            let t = tok.trim_matches(|c: char| !c.is_alphanumeric() && c != '@' && c != '.' && c != '_' && c != '-');
            t.contains('@')
                && t.find('@').map_or(false, |i| t[i + 1..].contains('.'))
                && !t.contains(' ')
        })
        .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric() && c != '@' && c != '.' && c != '_' && c != '-').to_string())
        .filter(|s| s.contains('@'))
        .collect();
    Ok(json!({ "emails": emails, "count": emails.len() }))
}

/// 16. Extract URLs
fn tool_extract_urls(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let lower = text.to_lowercase();
    let mut urls: Vec<String> = Vec::new();
    let mut i = 0;
    let bytes = text.as_bytes();
    while i < bytes.len() {
        if lower[i..].starts_with("http://") || lower[i..].starts_with("https://") {
            let start = i;
            let mut j = i;
            while j < bytes.len() && !bytes[j].is_ascii_whitespace() {
                j += 1;
            }
            // trim trailing punctuation
            let mut end = j;
            while end > start && ",.)]\"'>".contains(bytes[end - 1] as char) {
                end -= 1;
            }
            urls.push(text[start..end].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    Ok(json!({ "urls": urls, "count": urls.len() }))
}

/// 17. Head / Tail
fn tool_head_tail(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let n = opt_num(args, "n", 3).max(0) as usize;
    let lines: Vec<&str> = text.lines().collect();
    let head: Vec<String> = lines.iter().take(n).map(|s| s.to_string()).collect();
    let tail: Vec<String> = lines.iter().rev().take(n).rev().map(|s| s.to_string()).collect();
    Ok(json!({ "head": head, "tail": tail }))
}

/// 18. Number Format
fn tool_number_format(args: &Value) -> Result<Value, String> {
    let num = arg(args, "number")
        .and_then(|v| v.as_f64())
        .ok_or("missing or invalid number argument: number")?;
    let decimals = opt_num(args, "decimals", 2).max(0) as u32;
    let fixed = format!("{:.*}", decimals as usize, num);
    let (int_part, frac_part) = match fixed.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (fixed.clone(), None),
    };
    // insert thousands separators
    let mut int = String::new();
    for (idx, c) in int_part.chars().enumerate() {
        if idx > 0 && (int_part.len() - idx) % 3 == 0 {
            int.push(',');
        }
        int.push(c);
    }
    let formatted = match frac_part {
        Some(f) => format!("{}.{}", int, f),
        None => int,
    };
    Ok(json!({ "number": num, "formatted": formatted }))
}

/// 19. Timestamp Now
fn tool_timestamp_now(_args: &Value) -> Result<Value, String> {
    let now = chrono::Utc::now();
    Ok(json!({
        "unix": now.timestamp(),
        "iso": now.to_rfc3339(),
    }))
}

/// 20. Date Format
fn tool_date_format(args: &Value) -> Result<Value, String> {
    let ts = arg(args, "timestamp")
        .and_then(|v| v.as_i64())
        .ok_or("missing or invalid number argument: timestamp")?;
    let dt = chrono::DateTime::from_timestamp(ts, 0)
        .ok_or("invalid unix timestamp")?;
    Ok(json!({ "timestamp": ts, "iso": dt.to_rfc3339() }))
}

/// 21. SHA-256 Hash
fn tool_hash(args: &Value) -> Result<Value, String> {
    use sha2::{Digest, Sha256};
    let data = need_str(args, "data")?;
    let mut h = Sha256::new();
    h.update(data.as_bytes());
    let out = h.finalize();
    Ok(json!({ "data": data, "sha256": to_hex(&out) }))
}

fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// 22. Lorem Ipsum
fn tool_lorem_ipsum(args: &Value) -> Result<Value, String> {
    let n = opt_num(args, "sentences", 5).clamp(1, 100) as usize;
    const WORDS: &[&str] = &[
        "lorem", "ipsum", "dolor", "sit", "amet", "consectetur", "adipiscing", "elit",
        "sed", "do", "eiusmod", "tempor", "incididunt", "ut", "labore", "et", "dolore",
        "magna", "aliqua", "enim", "ad", "minim", "veniam", "quis", "nostrud",
    ];
    let mut state = lcg_seed();
    let mut sentences: Vec<String> = Vec::new();
    for _ in 0..n {
        let word_count = 6 + (rand_u64(&mut state) % 10) as usize;
        let words: Vec<String> = (0..word_count)
            .map(|_| WORDS[(rand_u64(&mut state) as usize) % WORDS.len()].to_string())
            .collect();
        let mut s = words.join(" ");
        s.push('.');
        sentences.push(s);
    }
    Ok(json!({ "sentences": n, "text": sentences.join(" ") }))
}

/// 23. Password Gen
fn tool_password_gen(args: &Value) -> Result<Value, String> {
    let len = opt_num(args, "length", 16).clamp(1, 128) as usize;
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()-_=+";
    let mut state = lcg_seed();
    let pw: String = (0..len)
        .map(|_| CHARSET[(rand_u64(&mut state) as usize) % CHARSET.len()] as char)
        .collect();
    Ok(json!({ "length": len, "password": pw }))
}

/// 24. CSV Parse
fn tool_csv_parse(args: &Value) -> Result<Value, String> {
    let csv = need_str(args, "csv")?;
    let rows = parse_csv(&csv);
    if rows.is_empty() {
        return Ok(json!({ "rows": [], "count": 0 }));
    }
    let headers = &rows[0];
    let out: Vec<Value> = rows
        .iter()
        .skip(1)
        .map(|row| {
            let mut obj = Map::new();
            for (i, h) in headers.iter().enumerate() {
                let val = row.get(i).cloned().unwrap_or_default();
                obj.insert(h.clone(), Value::String(val));
            }
            Value::Object(obj)
        })
        .collect();
    Ok(json!({ "rows": out, "count": out.len() }))
}

fn parse_csv(input: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' => in_quotes = true,
                ',' => {
                    row.push(std::mem::take(&mut field));
                }
                '\n' => {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                '\r' => {}
                _ => field.push(c),
            }
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

/// 25. JSON to CSV
fn tool_json_to_csv(args: &Value) -> Result<Value, String> {
    let arr = arg(args, "json")
        .and_then(|v| v.as_array())
        .ok_or("missing argument: json (must be an array)")?;
    if arr.is_empty() {
        return Ok(json!({ "csv": "", "rows": 0 }));
    }
    let mut headers: Vec<String> = Vec::new();
    for item in arr.iter() {
        if let Some(obj) = item.as_object() {
            for k in obj.keys() {
                if !headers.contains(k) {
                    headers.push(k.clone());
                }
            }
        }
    }
    let mut lines: Vec<String> = Vec::new();
    lines.push(headers.join(","));
    for item in arr.iter() {
        let fields: Vec<String> = headers
            .iter()
            .map(|h| {
                let v = item.get(h.as_str()).map(|x| x.to_string()).unwrap_or_default();
                csv_escape(&v)
            })
            .collect();
        lines.push(fields.join(","));
    }
    Ok(json!({ "csv": lines.join("\n"), "rows": arr.len() }))
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// 26. Text Replace
fn tool_text_replace(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let find = need_str(args, "find")?;
    let replace = need_str(args, "replace")?;
    let count = text.matches(&find).count();
    Ok(json!({ "count": count, "text": text.replace(&find, &replace) }))
}

/// 27. Truncate Text
fn tool_truncate_text(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let max = opt_num(args, "max", 100).max(1) as usize;
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        Ok(json!({ "text": text, "truncated": false, "length": chars.len() }))
    } else {
        let truncated: String = chars.iter().take(max).collect();
        Ok(json!({ "text": format!("{}…", truncated), "truncated": true, "length": chars.len() }))
    }
}

/// 28. List Ops
fn tool_list_ops(args: &Value) -> Result<Value, String> {
    let list = arg(args, "list")
        .and_then(|v| v.as_array())
        .ok_or("missing argument: list (must be an array)")?;
    let op = opt_str(args, "op", "sort");
    let mut out: Vec<Value> = list.to_vec();
    match op.as_str() {
        "reverse" => out.reverse(),
        "dedupe" => {
            let mut seen = std::collections::HashSet::new();
            out.retain(|v| seen.insert(v.to_string()));
        }
        _ => {
            out.sort_by(|a, b| {
                let ka = sort_key(a);
                let kb = sort_key(b);
                if ka.0 != kb.0 {
                    ka.0.cmp(&kb.0)
                } else if ka.0 == 0 {
                    ka.1.partial_cmp(&kb.1).unwrap_or(std::cmp::Ordering::Equal)
                } else {
                    ka.2.cmp(&kb.2)
                }
            });
        }
    }
    Ok(json!({ "op": op, "list": out }))
}

fn sort_key(v: &Value) -> (u8, f64, String) {
    match v.as_f64() {
        Some(n) => (0, n, String::new()),
        None => (1, 0.0, v.to_string()),
    }
}

/// 29. Palindrome Check
fn tool_palindrome_check(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let normalized: String = text
        .chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    let is_pal = normalized.chars().eq(normalized.chars().rev());
    Ok(json!({ "text": text, "normalized": normalized, "is_palindrome": is_pal }))
}

/// 30. Char Frequency
fn tool_char_frequency(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let mut counts: std::collections::HashMap<String, u64> =
        std::collections::HashMap::new();
    for c in text.chars() {
        *counts.entry(c.to_string()).or_insert(0) += 1;
    }
    let mut entries: Vec<(String, u64)> = counts.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let freq: Vec<Value> = entries
        .into_iter()
        .map(|(ch, count)| json!({ "char": ch, "count": count }))
        .collect();
    Ok(json!({ "frequency": freq }))
}
