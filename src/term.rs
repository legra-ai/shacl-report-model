//! The term types a report is made of.

use std::{fmt::Debug, hash::Hash};

use iri_rfc3987::Iri;
use rdf_structural_model::{Literal, LiteralFacets, Subject, Term};

/// An RDF term type that reports can hold.
///
/// Focus nodes, `sh:value` and `sh:sourceConstraint` are values of the
/// implementing type. The associated types name what the same RDF library uses
/// in the three narrower positions. A library with one term type for every
/// position names that type for [`Shape`](Self::Shape) and
/// [`Message`](Self::Message) too; the report constructors and decoders then
/// ask the values themselves whether they fit.
///
/// The model never asks a term for its text, so a term may refer to a literal
/// that is stored elsewhere.
///
/// Term equality must be RDF term equality: the report checks compare terms.
pub trait ReportTerm: Clone + Debug + Eq + Hash {
    /// The IRI type of the predicates in `sh:resultPath`.
    type Iri: Clone + Debug + Eq + Hash;
    /// The type of `sh:sourceShape` values.
    type Shape: ShapeTerm;
    /// The type of `sh:resultMessage` values.
    type Message: MessageTerm;
}

/// A term type used for `sh:sourceShape`.
pub trait ShapeTerm: Clone + Debug + Eq + Hash {
    /// Whether this term is an IRI or a blank node, the only terms that can
    /// identify a shape.
    fn is_iri_or_blank_node(&self) -> bool;
}

/// A term type used for `sh:resultMessage`.
pub trait MessageTerm: Clone + Debug + Eq + Hash {
    /// The datatype IRI of a literal, including `rdf:langString` and
    /// `rdf:dirLangString`; `None` when the term is not a literal.
    fn message_datatype(&self) -> Option<&str>;

    /// The language tag of a literal, without its base direction.
    fn message_language(&self) -> Option<&str>;
}

impl ReportTerm for Term {
    type Iri = Iri<String>;
    type Shape = Subject;
    type Message = Literal;
}

impl ShapeTerm for Subject {
    fn is_iri_or_blank_node(&self) -> bool {
        match self {
            Self::Iri(_) | Self::BlankNode(_) => true,
            Self::Extension(extension) => match *extension {},
        }
    }
}

impl MessageTerm for Literal {
    fn message_datatype(&self) -> Option<&str> {
        Some(self.metadata().datatype().as_str())
    }

    fn message_language(&self) -> Option<&str> {
        match self.metadata().facets() {
            LiteralFacets::None => None,
            LiteralFacets::Language(tag) | LiteralFacets::Directional { language: tag, .. } => {
                Some(tag.as_str())
            }
        }
    }
}
