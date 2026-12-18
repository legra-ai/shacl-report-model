//! Result messages (`sh:resultMessage`).

use rdf_structural_model::{
    Literal, LiteralFacets, RDF_DIR_LANG_STRING, RDF_LANG_STRING, XSD_STRING,
};

use crate::{ReportModelError, vocabulary};

/// The `sh:resultMessage` values of one result.
///
/// SHACL 1.2 Core: "While `sh:resultMessage` may have multiple values, there
/// should not be two values with the same language tag." The model enforces
/// that recommendation, treating messages without a tag as one language, and
/// accepts the `sh:message` datatypes: `xsd:string`, `rdf:langString`,
/// `rdf:dirLangString` and `rdf:HTML`. Tags compare case-insensitively.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "Vec<Literal>", into = "Vec<Literal>")]
pub struct ResultMessages(Vec<Literal>);

impl ResultMessages {
    /// No messages.
    #[must_use]
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Check a list of messages.
    ///
    /// # Errors
    ///
    /// Returns [`ReportModelError::MessageDatatype`] for a literal of another
    /// datatype and [`ReportModelError::DuplicateMessageLanguage`] when two
    /// messages share a language tag.
    pub fn try_new(messages: impl IntoIterator<Item = Literal>) -> Result<Self, ReportModelError> {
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
    pub fn try_push(&mut self, message: Literal) -> Result<(), ReportModelError> {
        let datatype = message.metadata().datatype().as_str();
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
        let language = language_of(&message);
        if self
            .0
            .iter()
            .any(|existing| language_of(existing) == language)
        {
            return Err(ReportModelError::DuplicateMessageLanguage { language });
        }
        self.0.push(message);
        Ok(())
    }

    /// The messages in insertion order.
    #[must_use]
    pub fn as_slice(&self) -> &[Literal] {
        &self.0
    }

    /// Whether there are no messages.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The message for a language tag, or the untagged message for `None`.
    #[must_use]
    pub fn for_language(&self, language: Option<&str>) -> Option<&Literal> {
        let wanted = language.map(str::to_ascii_lowercase);
        self.0.iter().find(|message| language_of(message) == wanted)
    }
}

/// The lower-cased language tag of a message, if any.
fn language_of(message: &Literal) -> Option<String> {
    match message.metadata().facets() {
        LiteralFacets::None => None,
        LiteralFacets::Language(tag) | LiteralFacets::Directional { language: tag, .. } => {
            Some(tag.as_str().to_ascii_lowercase())
        }
    }
}

impl TryFrom<Vec<Literal>> for ResultMessages {
    type Error = ReportModelError;

    fn try_from(messages: Vec<Literal>) -> Result<Self, Self::Error> {
        Self::try_new(messages)
    }
}

impl From<ResultMessages> for Vec<Literal> {
    fn from(messages: ResultMessages) -> Self {
        messages.0
    }
}
