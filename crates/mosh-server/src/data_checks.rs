//! Word frequency, diffing, random data, encoding and formatting.
//!
//! Split out of `tools.rs`, which had grown past the size ratchet. Same functions and
//! behaviour; the argument helpers and the registry stay in the parent module.

use serde_json::{json, Value};
use super::{arg, need_str, opt_str, opt_num, to_hex};

/// 8. Word Frequency
pub(crate) fn tool_word_freq(args: &Value) -> Result<Value, String> {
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
/// 9. Text Diff
pub(crate) fn tool_text_diff(args: &Value) -> Result<Value, String> {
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
/// 10. Random Gen
pub(crate) fn tool_random_gen(args: &Value) -> Result<Value, String> {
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

pub(crate) fn lcg_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0x9e37_79b9_7f4a_7c15)
        ^ (std::process::id() as u64).rotate_left(16)
}

pub(crate) fn rand_u64(state: &mut u64) -> u64 {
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
/// 11. Count Occurrences
pub(crate) fn tool_count_occurrences(args: &Value) -> Result<Value, String> {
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
/// 12. Reverse Text
pub(crate) fn tool_reverse_text(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let reversed: String = text.chars().rev().collect();
    Ok(json!({ "text": reversed }))
}

/// 13. Sort Lines
/// 13. Sort Lines
pub(crate) fn tool_sort_lines(args: &Value) -> Result<Value, String> {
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
/// 14. Dedupe Lines
pub(crate) fn tool_dedupe_lines(args: &Value) -> Result<Value, String> {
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
/// 15. Extract Emails
pub(crate) fn tool_extract_emails(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let emails: Vec<String> = text
        .split_whitespace()
        .filter(|tok| {
            let t = tok.trim_matches(|c: char| !c.is_alphanumeric() && c != '@' && c != '.' && c != '_' && c != '-');
            t.split_once('@').is_some_and(|(_, dom)| dom.contains('.'))
                && !t.contains(' ')
        })
        .map(|s| s.trim_matches(|c: char| !c.is_alphanumeric() && c != '@' && c != '.' && c != '_' && c != '-').to_string())
        .filter(|s| s.contains('@'))
        .collect();
    Ok(json!({ "emails": emails, "count": emails.len() }))
}

/// 16. Extract URLs
/// 16. Extract URLs
pub(crate) fn tool_extract_urls(args: &Value) -> Result<Value, String> {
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
/// 17. Head / Tail
pub(crate) fn tool_head_tail(args: &Value) -> Result<Value, String> {
    let text = need_str(args, "text")?;
    let n = opt_num(args, "n", 3).max(0) as usize;
    let lines: Vec<&str> = text.lines().collect();
    let head: Vec<String> = lines.iter().take(n).map(|s| s.to_string()).collect();
    let tail: Vec<String> = lines.iter().rev().take(n).rev().map(|s| s.to_string()).collect();
    Ok(json!({ "head": head, "tail": tail }))
}

/// 18. Number Format
/// 18. Number Format
pub(crate) fn tool_number_format(args: &Value) -> Result<Value, String> {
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
/// 19. Timestamp Now
pub(crate) fn tool_timestamp_now(_args: &Value) -> Result<Value, String> {
    let now = chrono::Utc::now();
    Ok(json!({
        "unix": now.timestamp(),
        "iso": now.to_rfc3339(),
    }))
}

/// 20. Date Format
/// 20. Date Format
pub(crate) fn tool_date_format(args: &Value) -> Result<Value, String> {
    let ts = arg(args, "timestamp")
        .and_then(|v| v.as_i64())
        .ok_or("missing or invalid number argument: timestamp")?;
    let dt = chrono::DateTime::from_timestamp(ts, 0)
        .ok_or("invalid unix timestamp")?;
    Ok(json!({ "timestamp": ts, "iso": dt.to_rfc3339() }))
}

/// 21. SHA-256 Hash
/// 21. SHA-256 Hash
pub(crate) fn tool_hash(args: &Value) -> Result<Value, String> {
    use sha2::{Digest, Sha256};
    let data = need_str(args, "data")?;
    let mut h = Sha256::new();
    h.update(data.as_bytes());
    let out = h.finalize();
    Ok(json!({ "data": data, "sha256": to_hex(&out) }))
}

