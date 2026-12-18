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
    /// Two result messages share a language tag.
    #[error("two sh:resultMessage values share the language tag {language:?}")]
    DuplicateMessageLanguage {
        /// The shared tag, or `None` for messages without a language tag.
        language: Option<String>,
    },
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
