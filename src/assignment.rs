//! SHACL 1.2 shape assignments (`sh:ShapeAssignment`, `sh:assignment`).

use rdf_structural_model::{Subject, Term};

use crate::{ReportModelError, ReportTerm, ShapeTerm};

/// One assignment of a shape to a focus node by a target declaration.
///
/// SHACL 1.2 Core: "Each instance of `sh:ShapeAssignment` MUST have exactly
/// one value for the property `sh:focusNode` and exactly one value for the
/// property `sh:sourceShape`." It is disjoint with `sh:ValidationResult`, so it
/// is a separate type.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    try_from = "AssignmentRecord<T>",
    bound(
        serialize = "T: ReportTerm + serde::Serialize, T::Shape: serde::Serialize",
        deserialize = "T: ReportTerm + serde::Deserialize<'de>, T::Shape: serde::Deserialize<'de>"
    )
)]
pub struct ShapeAssignment<T: ReportTerm = Term> {
    focus_node: T,
    source_shape: T::Shape,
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
}

impl<T: ReportTerm> ShapeAssignment<T> {
    /// Build an assignment from a term that may not identify a shape.
    ///
    /// # Errors
    ///
    /// Returns [`ReportModelError::SourceShapeKind`] unless the shape is an IRI
    /// or blank node.
    pub fn try_new(focus_node: T, source_shape: T::Shape) -> Result<Self, ReportModelError> {
        if !source_shape.is_iri_or_blank_node() {
            return Err(ReportModelError::SourceShapeKind);
        }
        Ok(Self {
            focus_node,
            source_shape,
        })
    }

    /// `sh:focusNode`.
    #[must_use]
    pub const fn focus_node(&self) -> &T {
        &self.focus_node
    }

    /// `sh:sourceShape`.
    #[must_use]
    pub const fn source_shape(&self) -> &T::Shape {
        &self.source_shape
    }
}

/// The unchecked wire form of [`ShapeAssignment`].
#[derive(serde::Deserialize)]
#[serde(
    rename = "ShapeAssignment",
    deny_unknown_fields,
    bound(
        deserialize = "T: ReportTerm + serde::Deserialize<'de>, T::Shape: serde::Deserialize<'de>"
    )
)]
struct AssignmentRecord<T: ReportTerm> {
    focus_node: T,
    source_shape: T::Shape,
}

impl<T: ReportTerm> TryFrom<AssignmentRecord<T>> for ShapeAssignment<T> {
    type Error = ReportModelError;

    fn try_from(record: AssignmentRecord<T>) -> Result<Self, Self::Error> {
        Self::try_new(record.focus_node, record.source_shape)
    }
}

/// The optional shape-assignment section of a report.
///
/// SHACL 1.2 Core lets a report carry `sh:nodeAssignmentCount`, "equal to the
/// total number of shape assignments", and `sh:assignment` values, "one value
/// for every pair of shape and focus node". When both are present the count
/// must equal the number of listed assignments, and no pair may repeat.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    try_from = "AssignmentsRecord<T>",
    into = "AssignmentsRecord<T>",
    bound(
        serialize = "T: ReportTerm + serde::Serialize, T::Shape: serde::Serialize",
        deserialize = "T: ReportTerm + serde::Deserialize<'de>, T::Shape: serde::Deserialize<'de>"
    )
)]
pub struct ShapeAssignments<T: ReportTerm = Term> {
    node_assignment_count: Option<u64>,
    assignments: Vec<ShapeAssignment<T>>,
}

impl<T: ReportTerm> ShapeAssignments<T> {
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
        assignments: Vec<ShapeAssignment<T>>,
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
    pub fn assignments(&self) -> &[ShapeAssignment<T>] {
        &self.assignments
    }
}

/// The unchecked wire form of [`ShapeAssignments`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(
    rename = "ShapeAssignments",
    deny_unknown_fields,
    bound(
        serialize = "T: ReportTerm + serde::Serialize, T::Shape: serde::Serialize",
        deserialize = "T: ReportTerm + serde::Deserialize<'de>, T::Shape: serde::Deserialize<'de>"
    )
)]
struct AssignmentsRecord<T: ReportTerm> {
    node_assignment_count: Option<u64>,
    assignments: Vec<ShapeAssignment<T>>,
}

impl<T: ReportTerm> TryFrom<AssignmentsRecord<T>> for ShapeAssignments<T> {
    type Error = ReportModelError;

    fn try_from(record: AssignmentsRecord<T>) -> Result<Self, Self::Error> {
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

impl<T: ReportTerm> Default for ShapeAssignments<T> {
    fn default() -> Self {
        Self::none()
    }
}

impl<T: ReportTerm> From<ShapeAssignments<T>> for AssignmentsRecord<T> {
    fn from(value: ShapeAssignments<T>) -> Self {
        Self {
            node_assignment_count: value.node_assignment_count,
            assignments: value.assignments,
        }
    }
}
