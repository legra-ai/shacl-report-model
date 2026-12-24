---
title: Specification coverage
permalink: /specification-coverage/
nav_order: 5
grapharch:
  subject: urn:shacl-report-model:guide:specification-coverage
---
# Specification coverage

This report inventories the SHACL validation report vocabulary and states,
term by term, whether this crate represents it. It is a breadth inventory of
the report model, not source-code coverage, a validator conformance score or a
W3C certificate.

Baselines:

- [SHACL 1.0 Recommendation](https://www.w3.org/TR/shacl/), Part A (Core) and Part B (SHACL-SPARQL), 20 July 2017.
- [SHACL 1.2 Core editor's draft](https://w3c.github.io/data-shapes/shacl12-core/), read 18 December 2026 (message sections 24 December 2026), and its [vocabulary](https://w3c.github.io/data-shapes/shacl12-vocabularies/shacl.ttl). The draft's section numbers are generated in the browser, so 1.2 rows cite section titles.

Shape declarations, including `sh:severity`, `sh:message` and the SHACL-AF
`sh:resultAnnotation` declarations of SPARQL validators, are covered by
[`shacl-structural-model`](https://legra-ai.github.io/shacl-structural-model/specification-coverage/).
This crate reuses its `Severity` and `ShaclPath` types.

## Status values

| Status | Meaning |
| --- | --- |
| Represented | A typed value (type, variant or field) holds the term, with constructor/Serde checks where the model owns them. |
| Boundary | The feature is validator behavior. The model holds the outcome; the validator decides it. |
| Not represented | No model type holds the term. Each such row is a gap. |

Evidence names a Rust type, variant or field and, where one exists, the
integration test that exercises it. `scripts/test_specification_coverage.py`
recomputes the summary below from the tables, checks that every cited
identifier and test file exists in the repository, and fails on drift.

<!-- specification-coverage:start -->
## Summary

| Specification | Represented | Boundary | Not represented | Total | Represented share |
| --- | ---: | ---: | ---: | ---: | ---: |
| SHACL 1.0 Core | 14 | 2 | 0 | 16 | 87.5% |
| SHACL 1.0 SPARQL | 1 | 1 | 0 | 2 | 50.0% |
| SHACL 1.2 Core | 15 | 2 | 0 | 17 | 88.2% |
| All specifications | 30 | 5 | 0 | 35 | 85.7% |
<!-- specification-coverage:end -->

Rows are unweighted. Boundary rows are not failures of this crate; they name
work a validator must do.

## SHACL 1.0 Core

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| `sh:ValidationReport` | 3.6.1 | Represented | `ValidationReport`, `tests/round_trip.rs` | |
| `sh:conforms` | 3.6.1.1 | Represented | `ValidationReport::conforms`, `tests/conformance.rs` | Derived from the results; decoding rejects a disagreeing value. |
| `sh:result` | 3.6.1.2 | Represented | `ValidationReport::results`, `tests/round_trip.rs` | |
| `sh:shapesGraphWellFormed` | 3.6.1.3 | Represented | `ValidationReport::shapes_graph_well_formed` | Absence distinct from `false`. |
| `sh:ValidationResult` | 3.6.2 | Represented | `ValidationResult`, `tests/round_trip.rs` | Mandatory properties are constructor arguments. |
| `sh:focusNode` | 3.6.2.1 | Represented | `ValidationResult::focus_node` | Any RDF term, including 1.2 triple terms. |
| `sh:resultPath` | 3.6.2.2 | Represented | `ValidationResult::result_path`, `ShaclPath` | Well-formed by construction of the shared path type. |
| `sh:value` | 3.6.2.3 | Represented | `ValidationResult::value` | At most one. |
| `sh:sourceShape` | 3.6.2.4 | Represented | `ValidationResult::source_shape`, `ShapeTerm`, `tests/custom_terms.rs` | IRI or blank node, for every term type. |
| `sh:sourceConstraintComponent` | 3.6.2.5 | Represented | `ValidationResult::source_constraint_component` | |
| `sh:detail` | 3.6.2.6 | Represented | `ValidationResult::details`, `tests/invariants.rs` | Depth bounded by `MAX_DETAIL_DEPTH`. |
| `sh:resultMessage` | 3.6.2.7 | Represented | `ResultMessages`, `MessageTerm`, `tests/invariants.rs`, `tests/custom_terms.rs` | |
| `sh:resultSeverity` | 3.6.2.8 | Represented | `ValidationResult::result_severity`, `Severity` | |
| `sh:Severity`, `sh:Violation`, `sh:Warning`, `sh:Info` as result severities | 2.1.4 | Represented | `Severity`, `tests/conformance.rs` | Reused from `shacl-structural-model`. |
| Choosing which results a validation produces | 3.6, 4 | Boundary | `ValidationResult` | Validators evaluate the shapes. |
| Copying blank-node paths into the results graph | 3.6.2.2 | Boundary | `ShaclPath` | RDF serialization of the report is consumer-owned. |

## SHACL 1.0 SPARQL

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| `sh:sourceConstraint` | 5.3.2 | Represented | `ValidationResult::source_constraint` | |
| Mapping solution bindings to result properties | 5.3.2 | Boundary | `ValidationResult` | Query execution is consumer-owned. |

## SHACL 1.2 Core

| Feature | Section | Status | Evidence | Note |
| --- | --- | --- | --- | --- |
| `sh:Debug`, `sh:Trace` and custom result severities | Declaring the Severity of a Shape or Constraint | Represented | `Severity::Debug`, `Severity::Trace`, `Severity::Custom`, `tests/conformance.rs` | Reused from `shacl-structural-model`. |
| `sh:conformanceDisallows`, default set | Conformance-Disallow Set | Represented | `ConformanceDisallows::Default`, `tests/conformance.rs` | Violation, Warning and Info; written as no triples. |
| `sh:conformanceDisallows`, explicit set | Conformance-Disallow Set | Represented | `ConformanceDisallows::explicit`, `tests/decode_rejection.rs` | Non-empty; any severity IRI. |
| `sh:conforms` false for every disallowed result | Conforms (sh:conforms) | Represented | `ValidationReport::try_with_conforms`, `tests/decode_rejection.rs` | |
| `sh:AbstractResult` | Validation Result (sh:ValidationResult) | Represented | `ValidationResult` | The draft's base class has one concrete subclass; its properties live on `ValidationResult`. |
| All `sh:message` values of the shape as `sh:resultMessage` | Declaring Messages for a Shape or Constraint | Represented | `ResultMessages::try_push`, `tests/invariants.rs` | Several messages may share a language tag: results have "exactly these messages", and one per language is only a "should". |
| `sh:detail` linking abstract results | Details (sh:detail) | Represented | `ValidationResult::try_with_detail`, `tests/invariants.rs` | |
| `sh:nodeAssignmentCount` | Node Assignment Count (sh:nodeAssignmentCount) | Represented | `ShapeAssignments::node_assignment_count`, `tests/decode_rejection.rs` | Equals the listed assignments when both are present. |
| `sh:assignment` | Assignment (sh:assignment) | Represented | `ShapeAssignments::assignments`, `tests/invariants.rs` | Pairs are distinct. |
| `sh:ShapeAssignment` | Validation Details (sh:ShapeAssignment) | Represented | `ShapeAssignment`, `tests/round_trip.rs` | Disjoint from `ValidationResult`. |
| `sh:conformsToShapesGraph` | Conforms To Shapes Graph (sh:conformsToShapesGraph) | Represented | `ConformsToShapesGraph`, `tests/round_trip.rs` | |
| `sh:ShaclActivity` | Vocabulary | Represented | `ShaclActivity`, `tests/round_trip.rs` | |
| `sh:ShaclAgent` | Vocabulary | Represented | `ShaclAgent`, `tests/round_trip.rs` | |
| `sh:usedDataGraph`, `sh:usedShapesGraph`, `sh:usedRulesGraph` | Vocabulary | Represented | `UsedGraphRole`, `ShaclActivity::used_graphs`, `tests/decode_rejection.rs` | Distinct graphs per property. |
| Triple-term focus nodes and values | Validation Result (sh:ValidationResult) | Represented | `Term::Triple`, `tests/round_trip.rs` | `rdf-structural-model` terms. |
| Severity derived from constraint-triple reifiers | Declaring the Severity of a Shape or Constraint | Boundary | `Severity` | The validator selects the severity it records. |
| Applying one disallow set to nested conformance checks | Conformance-Disallow Set | Boundary | `ConformanceDisallows` | Validators run the nested checks. |

The Core draft defers linking an activity to its report and agent to SHACL 1.2
Profiling, which defines no property yet; the model holds none until it does.
