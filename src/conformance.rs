//! The SHACL 1.2 conformance-disallow set (`sh:conformanceDisallows`).

use std::collections::BTreeSet;

use shacl_structural_model::Severity;

use crate::ReportModelError;

/// The severities whose results make a report non-conforming.
///
/// SHACL 1.2 Core: "The default set consists of `sh:Violation`, `sh:Warning`,
/// and `sh:Info`." A report without `sh:conformanceDisallows` values used the
/// default set; a report that used another set lists exactly its members.
/// `sh:Debug` and `sh:Trace` results never fail the default set.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "DisallowsRecord", into = "DisallowsRecord")]
pub enum ConformanceDisallows {
    /// The default set: Violation, Warning and Info. No triples are written.
    #[default]
    Default,
    /// An explicit, non-empty set written as `sh:conformanceDisallows` values.
    Explicit(BTreeSet<Severity>),
}

impl ConformanceDisallows {
    /// Build an explicit set.
    ///
    /// # Errors
    ///
    /// Returns [`ReportModelError::EmptyConformanceDisallows`] for an empty set:
    /// an absent `sh:conformanceDisallows` means the default set, so an empty
    /// explicit set has no RDF representation.
    pub fn explicit(
        severities: impl IntoIterator<Item = Severity>,
    ) -> Result<Self, ReportModelError> {
        let set: BTreeSet<Severity> = severities.into_iter().collect();
        if set.is_empty() {
            return Err(ReportModelError::EmptyConformanceDisallows);
        }
        Ok(Self::Explicit(set))
    }

    /// Whether a result of this severity makes the report non-conforming.
    #[must_use]
    pub fn disallows(&self, severity: &Severity) -> bool {
        match self {
            Self::Default => matches!(
                severity,
                Severity::Violation | Severity::Warning | Severity::Info
            ),
            Self::Explicit(set) => set.contains(severity),
        }
    }

    /// The `sh:conformanceDisallows` values to write; empty for the default set.
    pub fn written_values(&self) -> impl Iterator<Item = &Severity> {
        let explicit = match self {
            Self::Default => None,
            Self::Explicit(set) => Some(set.iter()),
        };
        explicit.into_iter().flatten()
    }
}

/// The wire form: the written `sh:conformanceDisallows` values.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
struct DisallowsRecord(Vec<Severity>);

impl TryFrom<DisallowsRecord> for ConformanceDisallows {
    type Error = ReportModelError;

    fn try_from(record: DisallowsRecord) -> Result<Self, Self::Error> {
        if record.0.is_empty() {
            Ok(Self::Default)
        } else {
            Self::explicit(record.0)
        }
    }
}

impl From<ConformanceDisallows> for DisallowsRecord {
    fn from(value: ConformanceDisallows) -> Self {
        match value {
            ConformanceDisallows::Default => Self(Vec::new()),
            ConformanceDisallows::Explicit(set) => Self(set.into_iter().collect()),
        }
    }
}
