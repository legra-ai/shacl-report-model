//! SHACL 1.2 shape assignments (`sh:ShapeAssignment`, `sh:assignment`).

use rdf_structural_model::{Subject, Term};

use crate::ReportModelError;

/// One assignment of a shape to a focus node by a target declaration.
///
/// SHACL 1.2 Core: "Each instance of `sh:ShapeAssignment` MUST have exactly
/// one value for the property `sh:focusNode` and exactly one value for the
/// property `sh:sourceShape`." It is disjoint with `sh:ValidationResult`, so it
/// is a separate type.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename = "ShapeAssignment", deny_unknown_fields)]
pub struct ShapeAssignment {
    focus_node: Term,
    source_shape: Subject,
}

impl ShapeAssignment {
    /// Build an assignment.
    #[must_use]
    pub const fn new(focus_node: Term, source_shape: Subject) -> Self {
        Self {
            focus_node,
            source_shape,
        }
    }

    /// `sh:focusNode`.
    #[must_use]
    pub const fn focus_node(&self) -> &Term {
        &self.focus_node
    }

    /// `sh:sourceShape`.
    #[must_use]
    pub const fn source_shape(&self) -> &Subject {
        &self.source_shape
    }
}

/// The optional shape-assignment section of a report.
///
/// SHACL 1.2 Core lets a report carry `sh:nodeAssignmentCount`, "equal to the
/// total number of shape assignments", and `sh:assignment` values, "one value
/// for every pair of shape and focus node". When both are present the count
/// must equal the number of listed assignments, and no pair may repeat.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "AssignmentsRecord", into = "AssignmentsRecord")]
pub struct ShapeAssignments {
    node_assignment_count: Option<u64>,
    assignments: Vec<ShapeAssignment>,
}

impl ShapeAssignments {
    /// No assignment information.
    #[must_use]
    pub const fn none() -> Self {
        Self {
            node_assignment_count: None,
            assignments: Vec::new(),
        }
    }

    /// Only `sh:nodeAssignmentCount`.
    #[must_use]
    pub const fn counted(count: u64) -> Self {
        Self {
            node_assignment_count: Some(count),
            assignments: Vec::new(),
        }
    }

    /// The complete list of assignments, optionally with its count.
    ///
    /// # Errors
    ///
    /// Returns [`ReportModelError::DuplicateAssignment`] for a repeated
    /// pair and [`ReportModelError::AssignmentCountMismatch`] when the count
    /// differs from the number of assignments.
    pub fn listed(
        assignments: Vec<ShapeAssignment>,
        with_count: bool,
    ) -> Result<Self, ReportModelError> {
        let count = with_count.then(|| u64::try_from(assignments.len()).unwrap_or(u64::MAX));
        Self::try_from(AssignmentsRecord {
            node_assignment_count: count,
            assignments,
        })
    }

    /// `sh:nodeAssignmentCount`.
    #[must_use]
    pub const fn node_assignment_count(&self) -> Option<u64> {
        self.node_assignment_count
    }

    /// `sh:assignment` values.
    #[must_use]
    pub fn assignments(&self) -> &[ShapeAssignment] {
        &self.assignments
    }
}

/// The unchecked wire form of [`ShapeAssignments`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(rename = "ShapeAssignments", deny_unknown_fields)]
struct AssignmentsRecord {
    node_assignment_count: Option<u64>,
    assignments: Vec<ShapeAssignment>,
}

impl TryFrom<AssignmentsRecord> for ShapeAssignments {
    type Error = ReportModelError;

    fn try_from(record: AssignmentsRecord) -> Result<Self, Self::Error> {
        let mut seen = std::collections::HashSet::new();
        if !record
            .assignments
            .iter()
            .all(|assignment| seen.insert(assignment))
        {
            return Err(ReportModelError::DuplicateAssignment);
        }
        if let Some(declared) = record.node_assignment_count {
            let listed = record.assignments.len();
            if listed > 0 && u64::try_from(listed).ok() != Some(declared) {
                return Err(ReportModelError::AssignmentCountMismatch { declared, listed });
            }
        }
        Ok(Self {
            node_assignment_count: record.node_assignment_count,
            assignments: record.assignments,
        })
    }
}

impl From<ShapeAssignments> for AssignmentsRecord {
    fn from(value: ShapeAssignments) -> Self {
        Self {
            node_assignment_count: value.node_assignment_count,
            assignments: value.assignments,
        }
    }
}
