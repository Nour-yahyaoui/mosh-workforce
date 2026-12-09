//! The message catalogue: one table per language, identical keys everywhere.
//!
//! Entries are plain `("key", "value")` pairs, one per line — the browser test fixture reads
//! these tables straight out of this file, so the page under test carries the real catalogue.
//! Keep that shape. The parity tests in `lib.rs` fail the build if a key exists in one language
//! but not another, or if a translation drops a `{placeholder}` the English string uses.
//!
//! Lines stay under 100 columns because `rustfmt` enforces that here; a translation too long for
//! one line is shortened rather than wrapped, since wrapping would break the one-pair-per-line
//! shape the fixture depends on.

/// English: the base table and the fallback of [`crate::t`].
#[rustfmt::skip]
pub(crate) static EN: &[(&str, &str)] = &[
    ("tier.heavy_title", "Heavy work: uses one of your daily coding requests"),
    ("tier.planning_title", "Planning and reasoning: unlimited"),
    ("tier.coding_label", "Coding"),
    ("tier.planning_label", "Planning"),
    ("tier.requests_left", "{left} of {allowance} coding requests left today"),
    ("tier.no_requests_left", "No coding requests left — resets at midnight ({resets_at})"),
    ("tier.coding_on", "Coding tier on: heavy work, one daily request each time."),
    ("tier.planning_on", "Planning tier on: unlimited reasoning."),
];

/// French, as Tunisia writes it.
#[rustfmt::skip]
pub(crate) static FR: &[(&str, &str)] = &[
    ("tier.heavy_title", "Travail lourd : une de vos requêtes de codage par jour"),
    ("tier.planning_title", "Planification et raisonnement : illimités"),
    ("tier.coding_label", "Codage"),
    ("tier.planning_label", "Planification"),
    ("tier.requests_left", "{left} sur {allowance} requêtes restantes aujourd'hui"),
    ("tier.no_requests_left", "Plus de requêtes — retour à minuit ({resets_at})"),
    ("tier.coding_on", "Codage activé : travail lourd, une requête par jour."),
    ("tier.planning_on", "Planification activée : raisonnement illimité."),
];

/// Modern Standard Arabic.
#[rustfmt::skip]
pub(crate) static AR: &[(&str, &str)] = &[
    ("tier.heavy_title", "العمل الثقيل: يستهلك واحدة من طلبات البرمجة اليومية"),
    ("tier.planning_title", "التخطيط والاستدلال: بلا حدود"),
    ("tier.coding_label", "برمجة"),
    ("tier.planning_label", "تخطيط"),
    ("tier.requests_left", "تبقّى {left} من {allowance} طلب برمجة اليوم"),
    ("tier.no_requests_left", "لا تبقّى طلبات — يُعاد الضبط عند منتصف الليل ({resets_at})"),
    ("tier.coding_on", "تفعيل البرمجة: عمل ثقيل، طلب واحد يوميًا."),
    ("tier.planning_on", "تفعيل التخطيط: استدلال بلا حدود."),
];

/// Derja: Tunisian Arabic in Arabic script.
#[rustfmt::skip]
pub(crate) static DERJA: &[(&str, &str)] = &[
    ("tier.heavy_title", "خدمة تقيلة: تاخد واحد من طلبات البرمجة اليومية"),
    ("tier.planning_title", "الخطط والتفكير: بلا حدود"),
    ("tier.coding_label", "برمجة"),
    ("tier.planning_label", "خطط"),
    ("tier.requests_left", "باقي {left} من {allowance} طلب برمجة اليوم"),
    ("tier.no_requests_left", "ما بقاش طلبات — يرجع للصفر على نص الليل ({resets_at})"),
    ("tier.coding_on", "البرمجة ولّات مفعّلة: خدمة تقيلة، طلب في النهار."),
    ("tier.planning_on", "الخطط ولّات مفعّلة: تفكير بلا حدود."),
];
