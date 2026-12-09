//! Lorem text, passwords, CSV, list operations and character counting.
//!
//! Split out of `tools.rs`, which had grown past the size ratchet. Same functions and
//! behaviour; the argument helpers and the registry stay in the parent module.

use serde_json::{json, Map, Value};
use super::{arg, need_str, opt_str, opt_num, lcg_seed, rand_u64};

pub(crate) fn to_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{:02x}", b));
    }
    s
}

/// 22. Lorem Ipsum
/// 22. Lorem Ipsum
pub(crate) fn tool_lorem_ipsum(args: &Value) -> Result<Value, String> {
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
/// 23. Password Gen
pub(crate) fn tool_password_gen(args: &Value) -> Result<Value, String> {
    let len = opt_num(args, "length", 16).clamp(1, 128) as usize;
    const CHARSET: &[u8] = b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()-_=+";
    let mut state = lcg_seed();
    let pw: String = (0..len)
        .map(|_| CHARSET[(rand_u64(&mut state) as usize) % CHARSET.len()] as char)
        .collect();
    Ok(json!({ "length": len, "password": pw }))
}

/// 24. CSV Parse
/// 24. CSV Parse
pub(crate) fn tool_csv_parse(args: &Value) -> Result<Value, String> {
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
/// 25. JSON to CSV
pub(crate) fn tool_json_to_csv(args: &Value) -> Result<Value, String> {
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
    let mut lines: Vec<String> = vec![headers.join(",")];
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
/// 26. Text Replace
pub(crate) fn tool_text_replace(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let find = need_str(args, "find")?;
    let replace = need_str(args, "replace")?;
    let count = text.matches(&find).count();
    Ok(json!({ "count": count, "text": text.replace(&find, &replace) }))
}

/// 27. Truncate Text
/// 27. Truncate Text
pub(crate) fn tool_truncate_text(args: &Value) -> Result<Value, String> {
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
/// 28. List Ops
pub(crate) fn tool_list_ops(args: &Value) -> Result<Value, String> {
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
/// 29. Palindrome Check
pub(crate) fn tool_palindrome_check(args: &Value) -> Result<Value, String> {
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
/// 30. Char Frequency
pub(crate) fn tool_char_frequency(args: &Value) -> Result<Value, String> {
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
