//! Validation reports (`sh:ValidationReport`).

use crate::{ConformanceDisallows, ReportModelError, ShapeAssignments, ValidationResult};

/// One SHACL validation report.
///
/// `sh:conforms` is derived, never supplied: SHACL 1.2 Core requires `false`
/// when any result has a severity in the disallowed set and conformance means
/// that no such result exists. Only the report's own `sh:result` values count;
/// `sh:detail` results explain them and do not decide conformance. Decoding
/// rejects a stored `conforms` value that disagrees with the results.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "ReportRecord")]
pub struct ValidationReport {
    conforms: bool,
    results: Vec<ValidationResult>,
    conformance_disallows: ConformanceDisallows,
    shapes_graph_well_formed: Option<bool>,
    shape_assignments: ShapeAssignments,
}

impl ValidationReport {
    /// Build a report from its results under a conformance-disallow set.
    #[must_use]
    pub fn new(
        results: Vec<ValidationResult>,
        conformance_disallows: ConformanceDisallows,
    ) -> Self {
        let conforms = Self::derive_conforms(&results, &conformance_disallows);
        Self {
            conforms,
            results,
            conformance_disallows,
            shapes_graph_well_formed: None,
            shape_assignments: ShapeAssignments::none(),
        }
    }

    /// Build a report and check a `sh:conforms` value read from elsewhere.
    ///
    /// # Errors
    ///
    /// Returns [`ReportModelError::ConformsMismatch`] when `declared` differs
    /// from the value the results imply.
    pub fn try_with_conforms(
        declared: bool,
        results: Vec<ValidationResult>,
        conformance_disallows: ConformanceDisallows,
    ) -> Result<Self, ReportModelError> {
        let report = Self::new(results, conformance_disallows);
        if report.conforms == declared {
            Ok(report)
        } else {
            Err(ReportModelError::ConformsMismatch {
                declared,
                derived: report.conforms,
            })
        }
    }

    /// Record `sh:shapesGraphWellFormed`.
    #[must_use]
    pub const fn with_shapes_graph_well_formed(mut self, well_formed: bool) -> Self {
        self.shapes_graph_well_formed = Some(well_formed);
        self
    }

    /// Record the SHACL 1.2 shape-assignment section.
    #[must_use]
    pub fn with_shape_assignments(mut self, assignments: ShapeAssignments) -> Self {
        self.shape_assignments = assignments;
        self
    }

    /// `sh:conforms`.
    #[must_use]
    pub const fn conforms(&self) -> bool {
        self.conforms
    }

    /// `sh:result` values.
    #[must_use]
    pub fn results(&self) -> &[ValidationResult] {
        &self.results
    }

    /// The disallowed severity set.
    #[must_use]
    pub const fn conformance_disallows(&self) -> &ConformanceDisallows {
        &self.conformance_disallows
    }

    /// `sh:shapesGraphWellFormed`; `None` when the processor did not say.
    #[must_use]
    pub const fn shapes_graph_well_formed(&self) -> Option<bool> {
        self.shapes_graph_well_formed
    }

    /// `sh:nodeAssignmentCount` and `sh:assignment`.
    #[must_use]
    pub const fn shape_assignments(&self) -> &ShapeAssignments {
        &self.shape_assignments
    }

    /// The results whose severity is in the disallowed set.
    pub fn disallowed_results(&self) -> impl Iterator<Item = &ValidationResult> {
        self.results.iter().filter(|result| {
            self.conformance_disallows
                .disallows(result.result_severity())
        })
    }

    fn derive_conforms(results: &[ValidationResult], disallows: &ConformanceDisallows) -> bool {
        !results
            .iter()
            .any(|result| disallows.disallows(result.result_severity()))
    }
}

impl Default for ValidationReport {
    /// A conforming report without results under the default set.
    fn default() -> Self {
        Self::new(Vec::new(), ConformanceDisallows::Default)
    }
}

/// The unchecked wire form of [`ValidationReport`].
#[derive(serde::Deserialize)]
#[serde(rename = "ValidationReport", deny_unknown_fields)]
struct ReportRecord {
    conforms: bool,
    results: Vec<ValidationResult>,
    conformance_disallows: ConformanceDisallows,
    shapes_graph_well_formed: Option<bool>,
    shape_assignments: ShapeAssignments,
}

impl TryFrom<ReportRecord> for ValidationReport {
    type Error = ReportModelError;

    fn try_from(record: ReportRecord) -> Result<Self, Self::Error> {
        let report = Self::try_with_conforms(
            record.conforms,
            record.results,
            record.conformance_disallows,
        )?
        .with_shape_assignments(record.shape_assignments);
        Ok(match record.shapes_graph_well_formed {
            Some(value) => report.with_shapes_graph_well_formed(value),
            None => report,
        })
    }
}
