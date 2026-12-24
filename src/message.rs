//! Result messages (`sh:resultMessage`).

use rdf_structural_model::{Literal, RDF_DIR_LANG_STRING, RDF_LANG_STRING, XSD_STRING};

use crate::{MessageTerm, ReportModelError, vocabulary};

/// The `sh:resultMessage` values of one result.
///
/// Messages have one of the `sh:message` datatypes: `xsd:string`,
/// `rdf:langString`, `rdf:dirLangString` or `rdf:HTML`. The same message
/// appears once, because `sh:resultMessage` values are a set of RDF terms.
///
/// Several messages may share a language tag. SHACL 1.2 Core says "there
/// should not be two values with the same language tag", but also that results
/// have "exactly these messages" that their shape declares, copied "from the
/// shapes graph into the results graph". A shape with two messages in one
/// language therefore leads a conforming processor to such a result.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(
    try_from = "Vec<M>",
    into = "Vec<M>",
    bound(
        serialize = "M: MessageTerm + serde::Serialize",
        deserialize = "M: MessageTerm + serde::Deserialize<'de>"
    )
)]
pub struct ResultMessages<M = Literal>(Vec<M>);

impl<M> ResultMessages<M> {
    /// No messages.
    #[must_use]
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// The messages in insertion order.
    #[must_use]
    pub fn as_slice(&self) -> &[M] {
        &self.0
    }

    /// Whether there are no messages.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl<M: MessageTerm> ResultMessages<M> {
    /// Check a list of messages.
    ///
    /// # Errors
    ///
    /// Returns [`ReportModelError::MessageDatatype`] for a literal of another
    /// datatype, [`ReportModelError::MessageNotLiteral`] for another kind of
    /// term and [`ReportModelError::DuplicateMessage`] for a repeated message.
    pub fn try_new(messages: impl IntoIterator<Item = M>) -> Result<Self, ReportModelError> {
        let mut checked = Self::new();
        for message in messages {
            checked.try_push(message)?;
        }
        Ok(checked)
    }

    /// Add one message.
    ///
    /// # Errors
    ///
    /// As for [`ResultMessages::try_new`]; the list is unchanged on error.
    pub fn try_push(&mut self, message: M) -> Result<(), ReportModelError> {
        let datatype = message
            .message_datatype()
            .ok_or(ReportModelError::MessageNotLiteral)?;
        if ![
            XSD_STRING,
            RDF_LANG_STRING,
            RDF_DIR_LANG_STRING,
            vocabulary::RDF_HTML,
        ]
        .contains(&datatype)
        {
            return Err(ReportModelError::MessageDatatype {
                datatype: datatype.to_owned(),
            });
        }
        if self.0.contains(&message) {
            return Err(ReportModelError::DuplicateMessage);
        }
        self.0.push(message);
        Ok(())
    }

    /// The first message with a language tag, compared case-insensitively, or
    /// the first untagged message for `None`.
    #[must_use]
    pub fn for_language(&self, language: Option<&str>) -> Option<&M> {
        self.0
            .iter()
            .find(|message| match (message.message_language(), language) {
                (Some(tag), Some(wanted)) => tag.eq_ignore_ascii_case(wanted),
                (None, None) => true,
                _ => false,
            })
    }
}

impl<M> Default for ResultMessages<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: MessageTerm> TryFrom<Vec<M>> for ResultMessages<M> {
    type Error = ReportModelError;

    fn try_from(messages: Vec<M>) -> Result<Self, Self::Error> {
        Self::try_new(messages)
    }
}

impl<M> From<ResultMessages<M>> for Vec<M> {
    fn from(messages: ResultMessages<M>) -> Self {
        messages.0
    }
}
