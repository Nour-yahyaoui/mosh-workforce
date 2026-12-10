//! Reading a provider's `/v1/models` answer.
//!
//! Small, and separate for a reason: the probe decides whether a key is worth keeping, and the
//! shape it parses is the one thing that differs between OpenAI-compatible providers. It sat in
//! `provider.rs` until that file reached its line ceiling.
//!
//! `/v1/models` returns a `data` array of `{ "id": ... }` objects.

use serde_json::Value;

pub fn parse_model_ids(body: &Value) -> Result<Vec<String>, String> {
    let list = body
        .get("data")
        .and_then(Value::as_array)
        .ok_or("Provider returned no model list")?;
    Ok(list
        .iter()
        .filter_map(|entry| entry.get("id").and_then(Value::as_str))
        .map(str::to_owned)
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Junk entries are skipped rather than fatal: a provider that adds a field must not make
    /// the key look broken.
    #[test]
    fn junk_entries_are_ignored() {
        let body = json!({ "data": [{ "id": "a" }, { "nope": 1 }, { "id": "b" }] });
        assert_eq!(parse_model_ids(&body).unwrap(), vec!["a", "b"]);
    }

    /// A key is only as good as the answer to this parse: no list must read as "no models",
    /// not as "no models and no error".
    #[test]
    fn a_missing_list_is_an_error() {
        assert!(parse_model_ids(&json!({})).is_err());
        assert!(parse_model_ids(&json!({ "data": "nope" })).is_err());
    }
}
