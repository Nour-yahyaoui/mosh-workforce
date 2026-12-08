//! mosh-i18n — Arabic, French, English and Derja strings.
//!
//! Owns the message catalogue for ar / fr / en plus Derja-flavoured Arabic, language
//! detection for mixed sentences, and Tunisian formatting: `dd/mm/yyyy`, 24-hour time,
//! `Africa/Tunis`, and `1 234,500 TND`.
//!
//! No crate may hardcode user-visible text; it asks this crate for a key.
