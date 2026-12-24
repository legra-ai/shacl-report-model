//! Validation results (`sh:ValidationResult`).

use iri_rfc3987::Iri;
use rdf_structural_model::{Subject, Term};
use shacl_structural_model::{Severity, ShaclPath};

use crate::{ReportModelError, ReportTerm, ResultMessages, ShapeTerm};

/// One SHACL validation result.
///
/// The three properties SHACL requires of every result, `sh:focusNode`,
/// `sh:resultSeverity` and `sh:sourceConstraintComponent`, are constructor
/// arguments. The optional single-valued properties `sh:resultPath`,
/// `sh:value`, `sh:sourceShape` and `sh:sourceConstraint` are `Option`s, so
/// "at most one" holds by construction. `sh:detail` results nest at most
/// [`ValidationResult::MAX_DETAIL_DEPTH`] levels.
///
/// `T` is the RDF term type; see [`ReportTerm`] for using another one than
/// [`rdf_structural_model::Term`].
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    try_from = "ResultRecord<T>",
    bound(
        serialize = "T: ReportTerm + serde::Serialize, T::Iri: serde::Serialize, \
                     T::Shape: serde::Serialize, T::Message: serde::Serialize",
        deserialize = "T: ReportTerm + serde::Deserialize<'de>, \
                       T::Iri: serde::Deserialize<'de>, T::Shape: serde::Deserialize<'de>, \
                       T::Message: serde::Deserialize<'de>"
    )
)]
pub struct ValidationResult<T: ReportTerm = Term> {
    focus_node: T,
    result_severity: Severity,
    source_constraint_component: Iri<String>,
    result_path: Option<ShaclPath<T::Iri>>,
    value: Option<T>,
    source_shape: Option<T::Shape>,
    source_constraint: Option<T>,
    result_messages: ResultMessages<T::Message>,
    details: Vec<ValidationResult<T>>,
}

/// The deepest accepted chain of `sh:detail` results, for every term type.
const MAX_DETAIL_DEPTH: usize = 32;

impl ValidationResult {
    /// The deepest accepted chain of `sh:detail` results below a result, for
    /// every term type.
    pub const MAX_DETAIL_DEPTH: usize = MAX_DETAIL_DEPTH;

    /// Set `sh:sourceShape`, an IRI or blank node.
    #[must_use]
    pub fn with_source_shape(mut self, shape: Subject) -> Self {
        self.source_shape = Some(shape);
        self
    }
}

impl<T: ReportTerm> ValidationResult<T> {
    /// Build a result from its mandatory properties.
    #[must_use]
    pub const fn new(
        focus_node: T,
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
    pub fn with_result_path(mut self, path: ShaclPath<T::Iri>) -> Self {
        self.result_path = Some(path);
        self
    }

    /// Set `sh:value`.
    #[must_use]
    pub fn with_value(mut self, value: T) -> Self {
        self.value = Some(value);
        self
    }

    /// Set `sh:sourceShape` from a term that may not identify a shape.
    ///
    /// # Errors
    ///
    /// Returns [`ReportModelError::SourceShapeKind`] unless the term is an IRI
    /// or blank node.
    pub fn try_with_source_shape(mut self, shape: T::Shape) -> Result<Self, ReportModelError> {
        if !shape.is_iri_or_blank_node() {
            return Err(ReportModelError::SourceShapeKind);
        }
        self.source_shape = Some(shape);
        Ok(self)
    }

    /// Set `sh:sourceConstraint`.
    #[must_use]
    pub fn with_source_constraint(mut self, constraint: T) -> Self {
        self.source_constraint = Some(constraint);
        self
    }

    /// Replace the `sh:resultMessage` values.
    #[must_use]
    pub fn with_messages(mut self, messages: ResultMessages<T::Message>) -> Self {
        self.result_messages = messages;
        self
    }

    /// Add one `sh:resultMessage` value.
    ///
    /// # Errors
    ///
    /// As for [`ResultMessages::try_push`].
    pub fn try_with_message(mut self, message: T::Message) -> Result<Self, ReportModelError> {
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
        if detail.detail_depth() + 1 > MAX_DETAIL_DEPTH {
            return Err(ReportModelError::DetailTooDeep {
                limit: MAX_DETAIL_DEPTH,
            });
        }
        self.details.push(detail);
        Ok(self)
    }

    /// `sh:focusNode`.
    #[must_use]
    pub const fn focus_node(&self) -> &T {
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
    pub const fn result_path(&self) -> Option<&ShaclPath<T::Iri>> {
        self.result_path.as_ref()
    }

    /// `sh:value`.
    #[must_use]
    pub const fn value(&self) -> Option<&T> {
        self.value.as_ref()
    }

    /// `sh:sourceShape`.
    #[must_use]
    pub const fn source_shape(&self) -> Option<&T::Shape> {
        self.source_shape.as_ref()
    }

    /// `sh:sourceConstraint`.
    #[must_use]
    pub const fn source_constraint(&self) -> Option<&T> {
        self.source_constraint.as_ref()
    }

    /// `sh:resultMessage`.
    #[must_use]
    pub const fn result_messages(&self) -> &ResultMessages<T::Message> {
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
#[serde(
    rename = "ValidationResult",
    deny_unknown_fields,
    bound(deserialize = "T: ReportTerm + serde::Deserialize<'de>, \
                       T::Iri: serde::Deserialize<'de>, T::Shape: serde::Deserialize<'de>, \
                       T::Message: serde::Deserialize<'de>")
)]
struct ResultRecord<T: ReportTerm> {
    focus_node: T,
    result_severity: Severity,
    source_constraint_component: Iri<String>,
    result_path: Option<ShaclPath<T::Iri>>,
    value: Option<T>,
    source_shape: Option<T::Shape>,
    source_constraint: Option<T>,
    result_messages: ResultMessages<T::Message>,
    details: Vec<ValidationResult<T>>,
}

impl<T: ReportTerm> TryFrom<ResultRecord<T>> for ValidationResult<T> {
    type Error = ReportModelError;

    fn try_from(record: ResultRecord<T>) -> Result<Self, Self::Error> {
        let mut result = Self::new(
            record.focus_node,
            record.result_severity,
            record.source_constraint_component,
        );
        result.result_path = record.result_path;
        result.value = record.value;
        result.source_constraint = record.source_constraint;
        result.result_messages = record.result_messages;
        if let Some(shape) = record.source_shape {
            result = result.try_with_source_shape(shape)?;
        }
        record
            .details
            .into_iter()
            .try_fold(result, Self::try_with_detail)
    }
}
