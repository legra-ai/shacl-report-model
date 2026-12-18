//! Validation results (`sh:ValidationResult`).

use iri_rfc3987::Iri;
use rdf_structural_model::{Literal, Subject, Term};
use shacl_structural_model::{Severity, ShaclPath};

use crate::{ReportModelError, ResultMessages};

/// One SHACL validation result.
///
/// The three properties SHACL requires of every result, `sh:focusNode`,
/// `sh:resultSeverity` and `sh:sourceConstraintComponent`, are constructor
/// arguments. The optional single-valued properties `sh:resultPath`,
/// `sh:value`, `sh:sourceShape` and `sh:sourceConstraint` are `Option`s, so
/// "at most one" holds by construction. `sh:detail` results nest at most
/// [`ValidationResult::MAX_DETAIL_DEPTH`] levels.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "ResultRecord")]
pub struct ValidationResult {
    focus_node: Term,
    result_severity: Severity,
    source_constraint_component: Iri<String>,
    result_path: Option<ShaclPath>,
    value: Option<Term>,
    source_shape: Option<Subject>,
    source_constraint: Option<Term>,
    result_messages: ResultMessages,
    details: Vec<ValidationResult>,
}

impl ValidationResult {
    /// The deepest accepted chain of `sh:detail` results below a result.
    pub const MAX_DETAIL_DEPTH: usize = 32;

    /// Build a result from its mandatory properties.
    #[must_use]
    pub const fn new(
        focus_node: Term,
        result_severity: Severity,
        source_constraint_component: Iri<String>,
    ) -> Self {
        Self {
            focus_node,
            result_severity,
            source_constraint_component,
            result_path: None,
            value: None,
            source_shape: None,
            source_constraint: None,
            result_messages: ResultMessages::new(),
            details: Vec::new(),
        }
    }

    /// Set `sh:resultPath`.
    #[must_use]
    pub fn with_result_path(mut self, path: ShaclPath) -> Self {
        self.result_path = Some(path);
        self
    }

    /// Set `sh:value`.
    #[must_use]
    pub fn with_value(mut self, value: Term) -> Self {
        self.value = Some(value);
        self
    }

    /// Set `sh:sourceShape`, an IRI or blank node.
    #[must_use]
    pub fn with_source_shape(mut self, shape: Subject) -> Self {
        self.source_shape = Some(shape);
        self
    }

    /// Set `sh:sourceConstraint`.
    #[must_use]
    pub fn with_source_constraint(mut self, constraint: Term) -> Self {
        self.source_constraint = Some(constraint);
        self
    }

    /// Replace the `sh:resultMessage` values.
    #[must_use]
    pub fn with_messages(mut self, messages: ResultMessages) -> Self {
        self.result_messages = messages;
        self
    }

    /// Add one `sh:resultMessage` value.
    ///
    /// # Errors
    ///
    /// As for [`ResultMessages::try_push`].
    pub fn try_with_message(mut self, message: Literal) -> Result<Self, ReportModelError> {
        self.result_messages.try_push(message)?;
        Ok(self)
    }

    /// Add one `sh:detail` result.
    ///
    /// # Errors
    ///
    /// Returns [`ReportModelError::DetailTooDeep`] if the nesting would exceed
    /// [`ValidationResult::MAX_DETAIL_DEPTH`].
    pub fn try_with_detail(mut self, detail: Self) -> Result<Self, ReportModelError> {
        if detail.detail_depth() + 1 > Self::MAX_DETAIL_DEPTH {
            return Err(ReportModelError::DetailTooDeep {
                limit: Self::MAX_DETAIL_DEPTH,
            });
        }
        self.details.push(detail);
        Ok(self)
    }

    /// `sh:focusNode`.
    #[must_use]
    pub const fn focus_node(&self) -> &Term {
        &self.focus_node
    }

    /// `sh:resultSeverity`.
    #[must_use]
    pub const fn result_severity(&self) -> &Severity {
        &self.result_severity
    }

    /// `sh:sourceConstraintComponent`.
    #[must_use]
    pub const fn source_constraint_component(&self) -> &Iri<String> {
        &self.source_constraint_component
    }

    /// `sh:resultPath`.
    #[must_use]
    pub const fn result_path(&self) -> Option<&ShaclPath> {
        self.result_path.as_ref()
    }

    /// `sh:value`.
    #[must_use]
    pub const fn value(&self) -> Option<&Term> {
        self.value.as_ref()
    }

    /// `sh:sourceShape`.
    #[must_use]
    pub const fn source_shape(&self) -> Option<&Subject> {
        self.source_shape.as_ref()
    }

    /// `sh:sourceConstraint`.
    #[must_use]
    pub const fn source_constraint(&self) -> Option<&Term> {
        self.source_constraint.as_ref()
    }

    /// `sh:resultMessage`.
    #[must_use]
    pub const fn result_messages(&self) -> &ResultMessages {
        &self.result_messages
    }

    /// `sh:detail`.
    #[must_use]
    pub fn details(&self) -> &[Self] {
        &self.details
    }

    /// The length of the longest `sh:detail` chain below this result.
    #[must_use]
    pub fn detail_depth(&self) -> usize {
        self.details
            .iter()
            .map(|detail| detail.detail_depth() + 1)
            .max()
            .unwrap_or(0)
    }
}

/// The unchecked wire form of [`ValidationResult`].
#[derive(serde::Deserialize)]
#[serde(rename = "ValidationResult", deny_unknown_fields)]
struct ResultRecord {
    focus_node: Term,
    result_severity: Severity,
    source_constraint_component: Iri<String>,
    result_path: Option<ShaclPath>,
    value: Option<Term>,
    source_shape: Option<Subject>,
    source_constraint: Option<Term>,
    result_messages: ResultMessages,
    details: Vec<ValidationResult>,
}

impl TryFrom<ResultRecord> for ValidationResult {
    type Error = ReportModelError;

    fn try_from(record: ResultRecord) -> Result<Self, Self::Error> {
        let mut result = Self::new(
            record.focus_node,
            record.result_severity,
            record.source_constraint_component,
        );
        result.result_path = record.result_path;
        result.value = record.value;
        result.source_shape = record.source_shape;
        result.source_constraint = record.source_constraint;
        result.result_messages = record.result_messages;
        record
            .details
            .into_iter()
            .try_fold(result, Self::try_with_detail)
    }
}
