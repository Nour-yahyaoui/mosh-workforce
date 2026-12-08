//! mosh-billing — Payment providers, kept switched off.
//!
//! Owns the `PaymentProvider` trait and its Tunisian implementations (Konnect first,
//! Flouci second), server-side webhook verification (a webhook body is never trusted:
//! the payment is re-fetched from the gateway), prepaid month packs, invoices in
//! millimes, and the manual bank-transfer fallback.
//!
//! `BILLING_ENABLED=false` must make every payment code path unreachable.
