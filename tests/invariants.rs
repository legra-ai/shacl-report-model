//! Constructor invariants of messages, details, assignments and activities.

mod common;

use common::{blank, english, iri, node, result, subject};
use rdf_structural_model::{BaseDirection, LanguageTag, Literal};
use shacl_report_model::{
    ReportModelError, ResultMessages, Severity, ShaclActivity, ShapeAssignment, ShapeAssignments,
    UsedGraphRole, ValidationResult, vocabulary,
};

#[test]
fn messages_may_share_a_language_tag() {
    // A shape may declare several messages in one language, and SHACL 1.2 Core
    // gives its results "exactly these messages".
    let upper = Literal::language_tagged("x", LanguageTag::try_new("EN".to_owned()).unwrap());
    let messages = ResultMessages::try_new([
        english("a"),
        upper,
        Literal::string("b"),
        Literal::string("c"),
    ])
    .unwrap();
    assert_eq!(messages.as_slice().len(), 4);
    assert_eq!(messages.for_language(Some("en")), Some(&english("a")));
    assert_eq!(messages.for_language(None), Some(&Literal::string("b")));
    assert_eq!(messages.for_language(Some("de")), None);
}

#[test]
fn directional_message_is_found_by_its_language() {
    let tag = LanguageTag::try_new("ar".to_owned()).unwrap();
    let directional = Literal::directional("x", tag.clone(), BaseDirection::Rtl);
    let messages =
        ResultMessages::try_new([directional.clone(), Literal::language_tagged("y", tag)]).unwrap();
    assert_eq!(messages.for_language(Some("AR")), Some(&directional));
}

#[test]
fn messages_reject_a_repeated_literal() {
    assert_eq!(
        ResultMessages::try_new([english("a"), english("a")]),
        Err(ReportModelError::DuplicateMessage)
    );
}

#[test]
fn messages_accept_string_and_html_datatypes_only() {
    let html = Literal::typed("<b>x</b>", iri(vocabulary::RDF_HTML)).unwrap();
    let messages = ResultMessages::try_new([html, english("x")]).unwrap();
    assert!(messages.for_language(Some("EN")).is_some());
    assert!(messages.for_language(None).is_some());
    let integer = Literal::typed("1", iri("http://www.w3.org/2001/XMLSchema#integer")).unwrap();
    assert!(matches!(
        ResultMessages::try_new([integer]),
        Err(ReportModelError::MessageDatatype { .. })
    ));
}

#[test]
fn try_push_leaves_messages_unchanged_on_error() {
    let mut messages = ResultMessages::try_new([english("a")]).unwrap();
    assert!(messages.try_push(english("a")).is_err());
    assert_eq!(messages.as_slice().len(), 1);
}

fn chain(depth: usize) -> ValidationResult {
    (0..depth).fold(result(Severity::Info), |inner, _| {
        result(Severity::Info).try_with_detail(inner).unwrap()
    })
}

#[test]
fn detail_depth_is_bounded() {
    let deepest = chain(ValidationResult::MAX_DETAIL_DEPTH - 1);
    assert_eq!(
        deepest.detail_depth(),
        ValidationResult::MAX_DETAIL_DEPTH - 1
    );
    let at_limit = result(Severity::Info).try_with_detail(deepest).unwrap();
    assert_eq!(
        result(Severity::Info).try_with_detail(at_limit),
        Err(ReportModelError::DetailTooDeep {
            limit: ValidationResult::MAX_DETAIL_DEPTH
        })
    );
}

#[test]
fn assignments_reject_repeated_pairs_and_wrong_counts() {
    let pair = ShapeAssignment::new(node("urn:a"), subject("urn:shape"));
    assert_eq!(
        ShapeAssignments::listed(vec![pair.clone(), pair.clone()], false),
        Err(ReportModelError::DuplicateAssignment)
    );
    let listed = ShapeAssignments::listed(vec![pair], true).unwrap();
    assert_eq!(listed.node_assignment_count(), Some(1));
    assert_eq!(
        <ShapeAssignments>::counted(7).node_assignment_count(),
        Some(7)
    );
    assert_eq!(<ShapeAssignments>::counted(7).assignments().len(), 0);
}

#[test]
fn activities_reject_a_repeated_graph_in_one_role() {
    let activity = ShaclActivity::new(blank("run"))
        .try_with_used_graph(UsedGraphRole::Shapes, subject("urn:g"))
        .unwrap();
    assert_eq!(
        activity.try_with_used_graph(UsedGraphRole::Shapes, subject("urn:g")),
        Err(ReportModelError::DuplicateUsedGraph {
            property: vocabulary::USED_SHAPES_GRAPH
        })
    );
}

#[test]
fn vocabulary_lists_distinct_shacl_iris() {
    let mut seen = std::collections::HashSet::new();
    for term in vocabulary::ALL {
        assert!(term.starts_with(vocabulary::NAMESPACE), "{term}");
        assert!(seen.insert(term), "{term} repeated");
    }
}
