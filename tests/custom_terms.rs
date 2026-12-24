//! Reports over a term type whose literals may be stored elsewhere.

use serde::{Deserialize, Serialize};
use shacl_report_model::{
    ConformanceDisallows, MessageTerm, ReportModelError, ReportTerm, ResultMessages, Severity,
    ShaclPath, ShapeAssignment, ShapeAssignments, ShapeTerm, ValidationReport, ValidationResult,
};

const STRING: &str = "http://www.w3.org/2001/XMLSchema#string";
const LANG_STRING: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#langString";
const BINARY: &str = "mime:application/octet-stream";

/// An application's own IRI type, here a position in its dictionary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
struct Name(u32);

/// One term type for every position. `Stored` knows a literal's digest,
/// datatype and language, but not its text.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
enum StoredTerm {
    Named(Name),
    Blank(u32),
    Inline(String),
    Stored {
        digest: [u8; 4],
        datatype: String,
        language: Option<String>,
    },
}

impl ReportTerm for StoredTerm {
    type Iri = Name;
    type Shape = Self;
    type Message = Self;
}

impl ShapeTerm for StoredTerm {
    fn is_iri_or_blank_node(&self) -> bool {
        matches!(self, Self::Named(_) | Self::Blank(_))
    }
}

impl MessageTerm for StoredTerm {
    fn message_datatype(&self) -> Option<&str> {
        match self {
            Self::Named(_) | Self::Blank(_) => None,
            Self::Inline(_) => Some(STRING),
            Self::Stored { datatype, .. } => Some(datatype),
        }
    }

    fn message_language(&self) -> Option<&str> {
        match self {
            Self::Stored { language, .. } => language.as_deref(),
            _ => None,
        }
    }
}

fn stored(digest: u8, datatype: &str, language: Option<&str>) -> StoredTerm {
    StoredTerm::Stored {
        digest: [digest; 4],
        datatype: datatype.to_owned(),
        language: language.map(str::to_owned),
    }
}

fn result() -> ValidationResult<StoredTerm> {
    ValidationResult::new(
        StoredTerm::Named(Name(1)),
        Severity::Violation,
        "http://www.w3.org/ns/shacl#DatatypeConstraintComponent"
            .parse()
            .unwrap(),
    )
}

fn report() -> ValidationReport<StoredTerm> {
    let messages =
        ResultMessages::try_new([stored(1, LANG_STRING, Some("en")), stored(2, STRING, None)])
            .unwrap();
    let detail = result().with_value(stored(3, STRING, None));
    let full = result()
        .with_result_path(ShaclPath::Inverse(Box::new(ShaclPath::Predicate(Name(2)))))
        .with_value(stored(9, BINARY, None))
        .try_with_source_shape(StoredTerm::Blank(4))
        .unwrap()
        .with_source_constraint(stored(8, BINARY, None))
        .with_messages(messages)
        .try_with_detail(detail)
        .unwrap();
    let pair =
        ShapeAssignment::try_new(stored(9, BINARY, None), StoredTerm::Named(Name(5))).unwrap();
    ValidationReport::new(vec![full], ConformanceDisallows::Default)
        .with_shape_assignments(ShapeAssignments::listed(vec![pair], true).unwrap())
}

#[test]
fn stored_literals_stay_references_through_both_encodings() {
    let report = report();
    let result = &report.results()[0];
    assert!(!report.conforms());
    assert_eq!(result.value(), Some(&stored(9, BINARY, None)));
    assert_eq!(
        result.result_messages().for_language(Some("EN")),
        Some(&stored(1, LANG_STRING, Some("en")))
    );
    let json = serde_json::to_string(&report).unwrap();
    assert_eq!(
        serde_json::from_str::<ValidationReport<StoredTerm>>(&json).unwrap(),
        report
    );
    let bytes = postcard::to_allocvec(&report).unwrap();
    assert_eq!(
        postcard::from_bytes::<ValidationReport<StoredTerm>>(&bytes).unwrap(),
        report
    );
}

#[test]
fn results_of_two_runs_combine_into_one_report() {
    let mut results = report().into_results();
    results.extend(report().into_results());
    let combined = ValidationReport::new(results, ConformanceDisallows::Default);
    assert_eq!(combined.results().len(), 2);
    assert!(!combined.conforms());
}

#[test]
fn literal_source_shapes_are_rejected() {
    for literal in [StoredTerm::Inline("x".to_owned()), stored(1, STRING, None)] {
        assert_eq!(
            result().try_with_source_shape(literal.clone()),
            Err(ReportModelError::SourceShapeKind)
        );
        assert_eq!(
            ShapeAssignment::try_new(StoredTerm::Named(Name(1)), literal),
            Err(ReportModelError::SourceShapeKind)
        );
    }
}

#[test]
fn messages_must_be_string_literals() {
    assert_eq!(
        result().try_with_message(StoredTerm::Named(Name(1))),
        Err(ReportModelError::MessageNotLiteral)
    );
    assert_eq!(
        result().try_with_message(stored(1, BINARY, None)),
        Err(ReportModelError::MessageDatatype {
            datatype: BINARY.to_owned()
        })
    );
    assert_eq!(
        ResultMessages::try_new([stored(1, STRING, None), stored(1, STRING, None)]),
        Err(ReportModelError::DuplicateMessage)
    );
}

/// Replace one value in a valid encoded report and require decoding to fail.
fn rejected(field: &str, value: &StoredTerm, needle: &str) {
    let mut json = serde_json::to_value(report()).unwrap();
    let target = json.pointer_mut(field).expect("field exists");
    *target = serde_json::to_value(value).unwrap();
    let error = serde_json::from_value::<ValidationReport<StoredTerm>>(json).unwrap_err();
    assert!(error.to_string().contains(needle), "{error}");
}

#[test]
fn decoding_checks_custom_terms() {
    let literal = StoredTerm::Inline("x".to_owned());
    rejected("/results/0/source_shape", &literal, "sh:sourceShape");
    rejected(
        "/shape_assignments/assignments/0/source_shape",
        &literal,
        "sh:sourceShape",
    );
    rejected(
        "/results/0/result_messages/0",
        &StoredTerm::Blank(1),
        "sh:resultMessage",
    );
    rejected(
        "/results/0/result_messages/0",
        &stored(1, BINARY, None),
        "datatype",
    );
}
