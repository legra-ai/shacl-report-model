//! Errors raised by checked report constructors and decoding.

/// A violated invariant of the SHACL validation report model.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ReportModelError {
    /// `sh:conforms` disagrees with the results and the disallowed severities.
    #[error("sh:conforms is {declared} but the results and disallowed severities imply {derived}")]
    ConformsMismatch {
        /// The declared `sh:conforms` value.
        declared: bool,
        /// The value derived from the results.
        derived: bool,
    },
    /// An explicit `sh:conformanceDisallows` set has no members.
    #[error("an explicit sh:conformanceDisallows set must not be empty")]
    EmptyConformanceDisallows,
    /// A result message is not a string, language-tagged string or HTML literal.
    #[error("sh:resultMessage literal has datatype {datatype}, expected a string or HTML literal")]
    MessageDatatype {
        /// The rejected datatype IRI.
        datatype: String,
    },
    /// A result message is an IRI, blank node or triple term.
    #[error("sh:resultMessage must be a literal")]
    MessageNotLiteral,
    /// The same result message is listed twice.
    #[error("the same literal appears in two sh:resultMessage values")]
    DuplicateMessage,
    /// A source shape is a literal or triple term.
    #[error("sh:sourceShape must be an IRI or blank node")]
    SourceShapeKind,
    /// `sh:detail` results nest deeper than [`crate::ValidationResult::MAX_DETAIL_DEPTH`].
    #[error("sh:detail nesting exceeds the limit of {limit}")]
    DetailTooDeep {
        /// The maximum accepted nesting depth.
        limit: usize,
    },
    /// The same focus node and shape pair appears in two shape assignments.
    #[error("the same focus node and shape appear in two sh:assignment values")]
    DuplicateAssignment,
    /// `sh:nodeAssignmentCount` disagrees with the listed `sh:assignment` values.
    #[error("sh:nodeAssignmentCount is {declared} but the report lists {listed} assignments")]
    AssignmentCountMismatch {
        /// The declared count.
        declared: u64,
        /// The number of listed assignments.
        listed: usize,
    },
    /// The same graph is listed twice for one `sh:used*Graph` property.
    #[error("the same graph is listed twice for {property}")]
    DuplicateUsedGraph {
        /// The full IRI of the repeated property.
        property: &'static str,
    },
}
