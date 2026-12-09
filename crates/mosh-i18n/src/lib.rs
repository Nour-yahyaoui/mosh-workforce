//! mosh-i18n — Arabic, French, English and Derja strings.
//!
//! Owns the message catalogue for ar / fr / en plus Derja-flavoured Arabic, language
//! detection for mixed sentences, and Tunisian formatting: `dd/mm/yyyy`, 24-hour time,
//! and `1 234,500 TND`.
//!
//! No crate may hardcode user-visible text; it asks this crate for a key.

mod catalogue;

use catalogue::{AR, DERJA, EN, FR};
use serde_json::{Map, Value};

/// A language the desk speaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    /// Interface English — the base of the catalogue and the fallback of [`t`].
    En,
    /// French, as Tunisia writes it.
    Fr,
    /// Modern Standard Arabic.
    Ar,
    /// Derja: Tunisian Arabic written in Arabic script.
    Derja,
}

impl Lang {
    /// Every language the catalogue carries.
    pub const ALL: [Lang; 4] = [Lang::En, Lang::Fr, Lang::Ar, Lang::Derja];

    /// Parse the tag a browser or an `Accept-Language` header sends: `"ar-TN"` and
    /// `"ar"` are both Arabic. An unknown tag is `None`, never a guess — the caller
    /// decides what the default should be.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let base = tag.split(['-', '_']).next().unwrap_or("");
        match base.to_ascii_lowercase().as_str() {
            "en" => Some(Lang::En),
            "fr" => Some(Lang::Fr),
            "ar" => Some(Lang::Ar),
            "derja" => Some(Lang::Derja),
            _ => None,
        }
    }

    /// The tag the catalogue and the URLs use.
    pub fn as_str(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Fr => "fr",
            Lang::Ar => "ar",
            Lang::Derja => "derja",
        }
    }
}

/// Text direction for a language: Arabic and Derja run right to left.
pub fn direction(lang: Lang) -> &'static str {
    match lang {
        Lang::Ar | Lang::Derja => "rtl",
        Lang::En | Lang::Fr => "ltr",
    }
}

/// Look up `key` in `lang`, fall back to English, then to the key itself.
///
/// Never panics and never returns nothing: a key nobody translated renders as the
/// key, so a typo is visible on screen instead of blank. While the parity test
/// `every_key_exists_in_every_language` holds, the English fallback cannot trigger —
/// it exists so a half-translated table can never panic either.
pub fn t(key: &'static str, lang: Lang) -> &'static str {
    lookup(lang, key).or_else(|| lookup(Lang::En, key)).unwrap_or(key)
}

fn table_for(lang: Lang) -> &'static [(&'static str, &'static str)] {
    match lang {
        Lang::En => EN,
        Lang::Fr => FR,
        Lang::Ar => AR,
        Lang::Derja => DERJA,
    }
}

fn lookup(lang: Lang, key: &str) -> Option<&'static str> {
    table_for(lang).iter().find(|entry| entry.0 == key).map(|entry| entry.1)
}

/// The whole bundle the embedded UI needs — every table plus each language's
/// direction — as one JSON object: `{"catalogue": {...}, "direction": {...}}`.
/// `apps/desk/src/ui.rs` splices it into the page as `__I18N_JSON__`.
pub fn bundle_json() -> String {
    let mut tables = Map::new();
    let mut directions = Map::new();
    for lang in Lang::ALL {
        let mut table = Map::new();
        for entry in table_for(lang) {
            table.insert(entry.0.to_string(), Value::String(entry.1.to_string()));
        }
        tables.insert(lang.as_str().to_string(), Value::Object(table));
        directions.insert(lang.as_str().to_string(), Value::String(direction(lang).to_string()));
    }
    let mut bundle = Map::new();
    bundle.insert("catalogue".to_string(), Value::Object(tables));
    bundle.insert("direction".to_string(), Value::Object(directions));
    Value::Object(bundle).to_string()
}

/// A calendar date as Tunisia writes it: day first — `dd/mm/yyyy`.
pub fn format_date(year: u32, month: u32, day: u32) -> String {
    format!("{day:02}/{month:02}/{year:04}")
}

/// A clock reading in 24-hour form — `HH:MM`, no AM/PM.
pub fn format_time(hour: u32, minute: u32) -> String {
    format!("{hour:02}:{minute:02}")
}

/// Money as the plan promises it: `1 234,500 TND`. The input is **millimes**, the
/// dinar's thousandth, because a balance that is a float is a balance that drifts.
/// Thousands group with a plain space; the decimal comma always carries three digits.
pub fn format_tnd(millimes: i64) -> String {
    let sign = if millimes < 0 { "-" } else { "" };
    let abs = millimes.unsigned_abs();
    let rest = abs % 1000;
    let digits = (abs / 1000).to_string();
    let mut grouped = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            grouped.push(' ');
        }
        grouped.push(digit);
    }
    format!("{sign}{grouped},{rest:03} TND")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sorted_keys(table: &[(&str, &str)]) -> Vec<String> {
        let mut found: Vec<String> = table.iter().map(|entry| entry.0.to_string()).collect();
        found.sort_unstable();
        found
    }

    fn placeholders(value: &str) -> Vec<&str> {
        let mut found: Vec<&str> = Vec::new();
        let mut rest = value;
        while let Some(start) = rest.find('{') {
            rest = &rest[start + 1..];
            match rest.find('}') {
                Some(end) => {
                    found.push(&rest[..end]);
                    rest = &rest[end + 1..];
                }
                None => break,
            }
        }
        found.sort_unstable();
        found
    }

    /// A key in one language and not another must fail here, not ship.
    #[test]
    fn every_key_exists_in_every_language() {
        let english = sorted_keys(EN);
        let mut unique = english.clone();
        unique.dedup();
        assert_eq!(unique.len(), english.len(), "en repeats a key");
        for (name, table) in [("fr", FR), ("ar", AR), ("derja", DERJA)] {
            let translated = sorted_keys(table);
            let mut unique = translated.clone();
            unique.dedup();
            assert_eq!(unique.len(), translated.len(), "{name} repeats a key");
            assert_eq!(translated, english, "{name} keys differ from en");
        }
    }

    /// A translation that drops a `{placeholder}` breaks the screen silently.
    #[test]
    fn every_translation_keeps_its_placeholders() {
        for (name, table) in [("fr", FR), ("ar", AR), ("derja", DERJA)] {
            for entry in table {
                let (key, value) = *entry;
                let english = EN.iter().find(|candidate| candidate.0 == key);
                let expected = english.map(|candidate| placeholders(candidate.1));
                assert_eq!(Some(placeholders(value)), expected, "{name}:{key} placeholder drift");
            }
        }
    }

    #[test]
    fn t_reads_the_requested_language_and_falls_back_to_the_key() {
        assert_eq!(t("tier.coding_label", Lang::En), "Coding");
        assert_eq!(t("tier.coding_label", Lang::Fr), "Codage");
        assert_eq!(t("tier.coding_label", Lang::Ar), "برمجة");
        assert_eq!(t("tier.coding_label", Lang::Derja), "برمجة");
        assert_eq!(t("tier.planning_label", Lang::Fr), "Planification");
        assert_eq!(t("tier.nope", Lang::Ar), "tier.nope");
    }

    #[test]
    fn from_tag_reads_the_tag_a_browser_sends() {
        assert_eq!(Lang::from_tag("ar-TN"), Some(Lang::Ar));
        assert_eq!(Lang::from_tag("ar"), Some(Lang::Ar));
        assert_eq!(Lang::from_tag("AR"), Some(Lang::Ar));
        assert_eq!(Lang::from_tag("fr-FR"), Some(Lang::Fr));
        assert_eq!(Lang::from_tag("en-US"), Some(Lang::En));
        assert_eq!(Lang::from_tag("derja"), Some(Lang::Derja));
        assert_eq!(Lang::from_tag("derja-TN"), Some(Lang::Derja));
        assert_eq!(Lang::from_tag("de-DE"), None);
        assert_eq!(Lang::from_tag(""), None);
    }

    #[test]
    fn direction_is_rtl_only_for_arabic_and_derja() {
        assert_eq!(direction(Lang::Ar), "rtl");
        assert_eq!(direction(Lang::Derja), "rtl");
        assert_eq!(direction(Lang::En), "ltr");
        assert_eq!(direction(Lang::Fr), "ltr");
    }

    #[test]
    fn bundle_json_carries_every_table_and_its_direction() {
        let bundle: Value = serde_json::from_str(&bundle_json()).expect("bundle is valid JSON");
        let catalogue = bundle["catalogue"].as_object().expect("catalogue object");
        assert_eq!(catalogue.len(), Lang::ALL.len());
        for lang in Lang::ALL {
            let name = lang.as_str();
            let table = &bundle["catalogue"][name];
            assert!(table.is_object(), "{name} table missing");
            assert_eq!(bundle["direction"][name], Value::String(direction(lang).to_string()));
            for entry in table_for(lang) {
                let expected = Value::String(entry.1.to_string());
                assert_eq!(table[entry.0], expected, "{name}:{}", entry.0);
            }
        }
    }

    #[test]
    fn dates_are_day_first() {
        assert_eq!(format_date(2026, 12, 9), "09/12/2026");
        assert_eq!(format_date(2026, 1, 5), "05/01/2026");
        assert_eq!(format_date(2024, 2, 29), "29/02/2024");
    }

    #[test]
    fn time_is_twenty_four_hour() {
        assert_eq!(format_time(0, 0), "00:00");
        assert_eq!(format_time(9, 7), "09:07");
        assert_eq!(format_time(13, 5), "13:05");
        assert_eq!(format_time(23, 59), "23:59");
    }

    #[test]
    fn money_groups_thousands_with_a_space_and_commits_the_decimal() {
        assert_eq!(format_tnd(0), "0,000 TND");
        assert_eq!(format_tnd(50), "0,050 TND");
        assert_eq!(format_tnd(1_000), "1,000 TND");
        assert_eq!(format_tnd(1_234_500), "1 234,500 TND");
        assert_eq!(format_tnd(1_000_000_000), "1 000 000,000 TND");
        assert_eq!(format_tnd(-1_500), "-1,500 TND");
    }
}
