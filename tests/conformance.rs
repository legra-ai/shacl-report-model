//! `sh:conforms` derivation under default and explicit disallow sets.

mod common;

use common::{iri, result};
use shacl_report_model::{ConformanceDisallows, ReportModelError, Severity, ValidationReport};

fn conforms(severity: Severity, disallows: ConformanceDisallows) -> bool {
    ValidationReport::new(vec![result(severity)], disallows).conforms()
}

#[test]
fn default_set_disallows_violation_warning_and_info() {
    for severity in [Severity::Violation, Severity::Warning, Severity::Info] {
        assert!(!conforms(severity, ConformanceDisallows::Default));
    }
}

#[test]
fn default_set_allows_debug_trace_and_custom_severities() {
    for severity in [
        Severity::Debug,
        Severity::Trace,
        Severity::Custom(iri("urn:custom")),
    ] {
        assert!(conforms(severity, ConformanceDisallows::Default));
    }
}

#[test]
fn explicit_violation_only_set_conforms_with_a_warning() {
    // The SHACL 1.2 Core example: conformanceDisallows sh:Violation, one warning.
    let only_violation = ConformanceDisallows::explicit([Severity::Violation]).unwrap();
    assert!(conforms(Severity::Warning, only_violation.clone()));
    assert!(!conforms(Severity::Violation, only_violation));
}

#[test]
fn explicit_set_can_disallow_custom_and_trace_severities() {
    let custom = Severity::Custom(iri("urn:custom"));
    let set = ConformanceDisallows::explicit([custom.clone(), Severity::Trace]).unwrap();
    assert!(!conforms(custom, set.clone()));
    assert!(!conforms(Severity::Trace, set.clone()));
    assert!(conforms(Severity::Violation, set.clone()));
    assert_eq!(set.written_values().count(), 2);
    assert_eq!(ConformanceDisallows::Default.written_values().count(), 0);
}

#[test]
fn empty_explicit_set_is_rejected() {
    assert_eq!(
        ConformanceDisallows::explicit([]),
        Err(ReportModelError::EmptyConformanceDisallows)
    );
}

#[test]
fn declared_conforms_must_match_results() {
    let error = ValidationReport::try_with_conforms(
        true,
        vec![result(Severity::Violation)],
        ConformanceDisallows::Default,
    )
    .unwrap_err();
    assert_eq!(
        error,
        ReportModelError::ConformsMismatch {
            declared: true,
            derived: false
        }
    );
    assert!(
        <ValidationReport>::try_with_conforms(false, vec![], ConformanceDisallows::Default)
            .is_err()
    );
    assert!(
        ValidationReport::try_with_conforms(
            true,
            vec![result(Severity::Debug)],
            ConformanceDisallows::Default
        )
        .unwrap()
        .conforms()
    );
}

#[test]
fn detail_results_do_not_decide_conformance() {
    let parent = result(Severity::Debug)
        .try_with_detail(result(Severity::Violation))
        .unwrap();
    let report = ValidationReport::new(vec![parent], ConformanceDisallows::Default);
    assert!(report.conforms());
    assert_eq!(report.disallowed_results().count(), 0);
}
