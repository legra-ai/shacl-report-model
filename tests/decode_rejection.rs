//! JSON and Postcard decoding reject values the constructors would refuse.

mod common;

use common::{english, iri, node, result, subject};
use rdf_structural_model::{Literal, Subject, Term};
use serde::{Serialize, de::DeserializeOwned};
use shacl_report_model::{
    ConformanceDisallows, Severity, ShaclActivity, ShaclPath, ShapeAssignment, ShapeAssignments,
    ValidationReport, ValidationResult,
};

/// Encode an unchecked mirror in both formats and require both decoders to fail.
fn rejected<T: DeserializeOwned + std::fmt::Debug>(mirror: &impl Serialize, needle: &str) {
    let json = serde_json::to_string(mirror).expect("JSON encode");
    let error = serde_json::from_str::<T>(&json).expect_err("JSON must reject");
    assert!(error.to_string().contains(needle), "{error}");
    let bytes = postcard::to_allocvec(mirror).expect("Postcard encode");
    assert!(
        postcard::from_bytes::<T>(&bytes).is_err(),
        "Postcard must reject"
    );
}

#[derive(Serialize)]
#[serde(rename = "ValidationReport")]
struct ReportMirror {
    conforms: bool,
    results: Vec<ValidationResult>,
    conformance_disallows: Vec<Severity>,
    shapes_graph_well_formed: Option<bool>,
    shape_assignments: AssignmentsMirror,
}

#[derive(Serialize)]
#[serde(rename = "ShapeAssignments")]
struct AssignmentsMirror {
    node_assignment_count: Option<u64>,
    assignments: Vec<ShapeAssignment>,
}

#[derive(Serialize)]
#[serde(rename = "ValidationResult")]
struct ResultMirror {
    focus_node: Term,
    result_severity: Severity,
    source_constraint_component: iri_rfc3987::Iri<String>,
    result_path: Option<ShaclPath>,
    value: Option<Term>,
    source_shape: Option<Subject>,
    source_constraint: Option<Term>,
    result_messages: Vec<Literal>,
    details: Vec<ResultMirror>,
}

impl ResultMirror {
    fn new() -> Self {
        Self {
            focus_node: node("urn:focus"),
            result_severity: Severity::Violation,
            source_constraint_component: iri("urn:component"),
            result_path: None,
            value: None,
            source_shape: None,
            source_constraint: None,
            result_messages: Vec::new(),
            details: Vec::new(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename = "ShaclActivity")]
struct ActivityMirror {
    id: Subject,
    used_data_graphs: Vec<Subject>,
    used_shapes_graphs: Vec<Subject>,
    used_rules_graphs: Vec<Subject>,
}

fn report(conforms: bool, results: Vec<ValidationResult>) -> ReportMirror {
    ReportMirror {
        conforms,
        results,
        conformance_disallows: Vec::new(),
        shapes_graph_well_formed: None,
        shape_assignments: AssignmentsMirror {
            node_assignment_count: None,
            assignments: vec![],
        },
    }
}

#[test]
fn conforms_true_with_a_violation_is_rejected() {
    rejected::<ValidationReport>(
        &report(true, vec![result(Severity::Violation)]),
        "sh:conforms",
    );
}

#[test]
fn conforms_false_without_disallowed_results_is_rejected() {
    rejected::<ValidationReport>(&report(false, vec![result(Severity::Trace)]), "sh:conforms");
}

#[test]
fn conforms_against_an_explicit_set_is_checked() {
    let mut mirror = report(true, vec![result(Severity::Warning)]);
    mirror.conformance_disallows = vec![Severity::Warning];
    rejected::<ValidationReport>(&mirror, "sh:conforms");
    mirror.conforms = false;
    let json = serde_json::to_string(&mirror).unwrap();
    let decoded: ValidationReport = serde_json::from_str(&json).unwrap();
    assert_eq!(
        decoded.conformance_disallows(),
        &ConformanceDisallows::explicit([Severity::Warning]).unwrap()
    );
}

#[test]
fn assignment_count_mismatch_and_duplicates_are_rejected() {
    let pair = ShapeAssignment::new(node("urn:a"), subject("urn:shape"));
    let mut mirror = report(true, vec![]);
    mirror.shape_assignments = AssignmentsMirror {
        node_assignment_count: Some(2),
        assignments: vec![pair.clone()],
    };
    rejected::<ValidationReport>(&mirror, "sh:nodeAssignmentCount");
    mirror.shape_assignments = AssignmentsMirror {
        node_assignment_count: None,
        assignments: vec![pair.clone(), pair],
    };
    rejected::<ShapeAssignments>(&mirror.shape_assignments, "sh:assignment");
}

#[test]
fn duplicate_message_languages_are_rejected() {
    let mut mirror = ResultMirror::new();
    mirror.result_messages = vec![english("a"), english("b")];
    rejected::<ValidationResult>(&mirror, "language tag");
}

#[test]
fn non_string_messages_are_rejected() {
    let mut mirror = ResultMirror::new();
    mirror.result_messages =
        vec![Literal::typed("1", iri("http://www.w3.org/2001/XMLSchema#integer")).unwrap()];
    rejected::<ValidationResult>(&mirror, "datatype");
}

#[test]
fn over_deep_detail_chains_are_rejected() {
    let mut mirror = ResultMirror::new();
    for _ in 0..=ValidationResult::MAX_DETAIL_DEPTH {
        let mut parent = ResultMirror::new();
        parent.details.push(mirror);
        mirror = parent;
    }
    rejected::<ValidationResult>(&mirror, "sh:detail");
}

#[test]
fn repeated_used_graphs_are_rejected() {
    let mirror = ActivityMirror {
        id: subject("urn:run"),
        used_data_graphs: vec![],
        used_shapes_graphs: vec![],
        used_rules_graphs: vec![subject("urn:rules"), subject("urn:rules")],
    };
    rejected::<ShaclActivity>(&mirror, "usedRulesGraph");
}

#[test]
fn unknown_fields_and_invalid_iris_are_rejected() {
    let mut json = serde_json::to_value(result(Severity::Info)).unwrap();
    json.as_object_mut()
        .unwrap()
        .insert("extra".to_owned(), serde_json::Value::Bool(true));
    assert!(serde_json::from_value::<ValidationResult>(json).is_err());
    let mut json = serde_json::to_value(result(Severity::Info)).unwrap();
    json["source_constraint_component"] = serde_json::Value::String("not an iri".to_owned());
    assert!(serde_json::from_value::<ValidationResult>(json).is_err());
}

#[test]
fn truncated_postcard_is_rejected() {
    let bytes = postcard::to_allocvec(&common::full_report()).unwrap();
    for length in [0, 1, bytes.len() / 2, bytes.len() - 1] {
        assert!(postcard::from_bytes::<ValidationReport>(&bytes[..length]).is_err());
    }
}
