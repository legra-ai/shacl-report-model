//! JSON and Postcard round trips of every report-model value.

mod common;

use common::{blank, full_report, full_result, subject};
use serde::{Serialize, de::DeserializeOwned};
use shacl_report_model::{
    ConformsToShapesGraph, ShaclActivity, ShaclAgent, UsedGraphRole, ValidationReport,
};

fn round_trip<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(value: &T) {
    let json = serde_json::to_string(value).expect("JSON encode");
    assert_eq!(
        &serde_json::from_str::<T>(&json).expect("JSON decode"),
        value
    );
    let bytes = postcard::to_allocvec(value).expect("Postcard encode");
    assert_eq!(
        &postcard::from_bytes::<T>(&bytes).expect("Postcard decode"),
        value
    );
}

#[test]
fn full_report_round_trips() {
    let report = full_report();
    assert!(!report.conforms());
    assert_eq!(report.results()[0].detail_depth(), 1);
    round_trip(&report);
}

#[test]
fn full_result_round_trips() {
    round_trip(&full_result());
}

#[test]
fn empty_report_round_trips_and_conforms() {
    let report = ValidationReport::default();
    assert!(report.conforms());
    round_trip(&report);
}

#[test]
fn activity_agent_and_conformance_claim_round_trip() {
    let activity = ShaclActivity::new(subject("https://example.org/run/1"))
        .try_with_used_graph(UsedGraphRole::Data, subject("https://example.org/data"))
        .and_then(|a| a.try_with_used_graph(UsedGraphRole::Shapes, blank("shapes")))
        .and_then(|a| {
            a.try_with_used_graph(UsedGraphRole::Rules, subject("https://example.org/rules"))
        })
        .and_then(|a| a.try_with_used_graph(UsedGraphRole::Data, blank("shapes")))
        .expect("distinct graphs per role");
    assert_eq!(activity.used_graphs(UsedGraphRole::Data).len(), 2);
    round_trip(&activity);
    round_trip(&ShaclAgent::new(subject("https://example.org/validator")));
    round_trip(&ConformsToShapesGraph::new(
        subject("https://example.org/data"),
        subject("https://example.org/shapes"),
    ));
}

#[test]
fn triple_term_focus_node_and_value_round_trip() {
    use common::{iri, node, result};
    use rdf_structural_model::{Term, Triple};
    use shacl_report_model::{Severity, ValidationResult};

    let statement = Term::Triple(Box::new(Triple::new(
        subject("https://example.org/alice"),
        iri("https://example.org/knows"),
        node("https://example.org/bob"),
    )));
    let checked = ValidationResult::new(
        statement.clone(),
        Severity::Violation,
        iri("http://www.w3.org/ns/shacl#ReifierShapeConstraintComponent"),
    )
    .with_value(statement);
    assert!(matches!(checked.focus_node(), Term::Triple(_)));
    round_trip(&checked);
    round_trip(&result(Severity::Trace).with_value(node("urn:value")));
}
