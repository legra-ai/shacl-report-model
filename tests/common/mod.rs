//! Shared fixtures for the integration tests.

#![allow(dead_code)]

use iri_rfc3987::Iri;
use rdf_structural_model::{BlankNodeId, LanguageTag, Literal, Subject, Term};
use shacl_report_model::{
    ConformanceDisallows, ResultMessages, Severity, ShaclPath, ShapeAssignment, ShapeAssignments,
    ValidationReport, ValidationResult,
};

pub fn iri(text: &str) -> Iri<String> {
    Iri::parse(text).expect("valid test IRI").into()
}

pub fn node(text: &str) -> Term {
    Term::iri(iri(text))
}

pub fn subject(text: &str) -> Subject {
    Subject::Iri(iri(text))
}

pub fn blank(label: &str) -> Subject {
    Subject::BlankNode(BlankNodeId::try_new(iri("urn:scope"), label.to_owned()).expect("label"))
}

pub fn english(text: &str) -> Literal {
    Literal::language_tagged(text, LanguageTag::try_new("en".to_owned()).expect("tag"))
}

pub fn result(severity: Severity) -> ValidationResult {
    ValidationResult::new(
        node("https://example.org/alice"),
        severity,
        iri("http://www.w3.org/ns/shacl#MinCountConstraintComponent"),
    )
}

/// A result that sets every optional property, with a nested detail.
pub fn full_result() -> ValidationResult {
    let detail = result(Severity::Info)
        .with_value(Term::literal(Literal::string("nested")))
        .with_source_shape(blank("detail-shape"));
    result(Severity::Violation)
        .with_result_path(ShaclPath::Sequence(vec![
            ShaclPath::Predicate(iri("https://example.org/address")),
            ShaclPath::Inverse(Box::new(ShaclPath::Predicate(iri(
                "https://example.org/city",
            )))),
        ]))
        .with_value(Term::literal(english("twenty two")))
        .with_source_shape(subject("https://example.org/PersonShape"))
        .with_source_constraint(node("https://example.org/constraint"))
        .with_messages(
            ResultMessages::try_new([Literal::string("plain"), english("English")])
                .expect("distinct languages"),
        )
        .try_with_detail(detail)
        .expect("shallow detail")
}

pub fn full_report() -> ValidationReport {
    let assignments = ShapeAssignments::listed(
        vec![
            ShapeAssignment::new(
                node("https://example.org/alice"),
                subject("https://example.org/PersonShape"),
            ),
            ShapeAssignment::new(node("https://example.org/bob"), blank("anonymous-shape")),
        ],
        true,
    )
    .expect("distinct assignments");
    ValidationReport::new(
        vec![
            full_result(),
            result(Severity::Custom(iri("https://example.org/Notice"))),
        ],
        ConformanceDisallows::explicit([Severity::Violation, Severity::Warning])
            .expect("non-empty"),
    )
    .with_shapes_graph_well_formed(true)
    .with_shape_assignments(assignments)
}
