//! Compile the Rust examples in the packaged public guides.

#[doc = include_str!("../docs/guides/getting-started.md")]
mod getting_started {}

#[doc = include_str!("../docs/guides/provenance.md")]
mod provenance {}

#[doc = include_str!("../docs/guides/reports-and-results.md")]
mod reports_and_results {}
