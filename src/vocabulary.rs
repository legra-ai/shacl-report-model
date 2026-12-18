//! The SHACL validation report vocabulary IRIs this crate models.
//!
//! Every constant is a full IRI in the `http://www.w3.org/ns/shacl#`
//! namespace. Severity IRIs (`sh:Violation`, `sh:Warning`, `sh:Info`,
//! `sh:Debug`, `sh:Trace`) are not repeated here: they belong to
//! [`shacl_structural_model::vocabulary`] and its [`Severity`] type, which this
//! crate reuses.
//!
//! [`Severity`]: shacl_structural_model::Severity

/// Expand a SHACL local name into its full IRI literal.
macro_rules! sh {
    ($local:literal) => {
        concat!("http://www.w3.org/ns/shacl#", $local)
    };
}

/// The SHACL namespace IRI, `sh:`.
pub const NAMESPACE: &str = sh!("");

/// `sh:ValidationReport`, the class of validation reports.
pub const VALIDATION_REPORT: &str = sh!("ValidationReport");
/// `sh:conforms`, the report's conformance outcome.
pub const CONFORMS: &str = sh!("conforms");
/// `sh:result`, a validation result of a report.
pub const RESULT: &str = sh!("result");
/// `sh:shapesGraphWellFormed`, whether the processor checked the shapes graph.
pub const SHAPES_GRAPH_WELL_FORMED: &str = sh!("shapesGraphWellFormed");
/// `sh:conformanceDisallows`, a SHACL 1.2 member of the disallowed severity set.
pub const CONFORMANCE_DISALLOWS: &str = sh!("conformanceDisallows");
/// `sh:nodeAssignmentCount`, the SHACL 1.2 number of shape assignments.
pub const NODE_ASSIGNMENT_COUNT: &str = sh!("nodeAssignmentCount");
/// `sh:assignment`, a SHACL 1.2 shape assignment listed by a report.
pub const ASSIGNMENT: &str = sh!("assignment");
/// `sh:ShapeAssignment`, the SHACL 1.2 class of shape assignments.
pub const SHAPE_ASSIGNMENT: &str = sh!("ShapeAssignment");

/// `sh:AbstractResult`, the base class of validation results.
pub const ABSTRACT_RESULT: &str = sh!("AbstractResult");
/// `sh:ValidationResult`, the class of validation results.
pub const VALIDATION_RESULT: &str = sh!("ValidationResult");
/// `sh:focusNode`, the focus node that caused a result.
pub const FOCUS_NODE: &str = sh!("focusNode");
/// `sh:resultPath`, the property path of a result.
pub const RESULT_PATH: &str = sh!("resultPath");
/// `sh:value`, the value node that caused a result.
pub const VALUE: &str = sh!("value");
/// `sh:sourceShape`, the shape that produced a result.
pub const SOURCE_SHAPE: &str = sh!("sourceShape");
/// `sh:sourceConstraintComponent`, the component that produced a result.
pub const SOURCE_CONSTRAINT_COMPONENT: &str = sh!("sourceConstraintComponent");
/// `sh:sourceConstraint`, the constraint that was validated.
pub const SOURCE_CONSTRAINT: &str = sh!("sourceConstraint");
/// `sh:resultSeverity`, the severity of a result.
pub const RESULT_SEVERITY: &str = sh!("resultSeverity");
/// `sh:resultMessage`, a message of a result.
pub const RESULT_MESSAGE: &str = sh!("resultMessage");
/// `sh:detail`, a nested result that explains a result.
pub const DETAIL: &str = sh!("detail");
/// `sh:Severity`, the class of severities.
pub const SEVERITY: &str = sh!("Severity");

/// `sh:conformsToShapesGraph`, a SHACL 1.2 data-graph conformance claim.
pub const CONFORMS_TO_SHAPES_GRAPH: &str = sh!("conformsToShapesGraph");

/// `sh:ShaclActivity`, the SHACL 1.2 class of SHACL processing activities.
pub const SHACL_ACTIVITY: &str = sh!("ShaclActivity");
/// `sh:ShaclAgent`, the SHACL 1.2 class of agents responsible for activities.
pub const SHACL_AGENT: &str = sh!("ShaclAgent");
/// `sh:usedDataGraph`, a data graph used by an activity.
pub const USED_DATA_GRAPH: &str = sh!("usedDataGraph");
/// `sh:usedShapesGraph`, a shapes graph used by an activity.
pub const USED_SHAPES_GRAPH: &str = sh!("usedShapesGraph");
/// `sh:usedRulesGraph`, a rules graph used by an activity.
pub const USED_RULES_GRAPH: &str = sh!("usedRulesGraph");

/// The datatype IRI `rdf:HTML`, an accepted result-message datatype.
pub const RDF_HTML: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#HTML";

/// Every report-vocabulary IRI this crate models, in declaration order.
pub const ALL: [&str; 26] = [
    VALIDATION_REPORT,
    CONFORMS,
    RESULT,
    SHAPES_GRAPH_WELL_FORMED,
    CONFORMANCE_DISALLOWS,
    NODE_ASSIGNMENT_COUNT,
    ASSIGNMENT,
    SHAPE_ASSIGNMENT,
    ABSTRACT_RESULT,
    VALIDATION_RESULT,
    FOCUS_NODE,
    RESULT_PATH,
    VALUE,
    SOURCE_SHAPE,
    SOURCE_CONSTRAINT_COMPONENT,
    SOURCE_CONSTRAINT,
    RESULT_SEVERITY,
    RESULT_MESSAGE,
    DETAIL,
    SEVERITY,
    CONFORMS_TO_SHAPES_GRAPH,
    SHACL_ACTIVITY,
    SHACL_AGENT,
    USED_DATA_GRAPH,
    USED_SHAPES_GRAPH,
    USED_RULES_GRAPH,
];
