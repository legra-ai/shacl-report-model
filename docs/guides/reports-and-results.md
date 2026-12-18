---
title: Reports and results
permalink: /reports-and-results/
nav_order: 2
grapharch:
  subject: urn:shacl-report-model:guide:reports-and-results
---

# Reports and results

## Validation report

`ValidationReport` models `sh:ValidationReport`:

| Property | Model | Rule |
| --- | --- | --- |
| `sh:conforms` | `ValidationReport::conforms` | Derived: `false` exactly when a top-level `sh:result` has a disallowed severity. |
| `sh:result` | `ValidationReport::results` | Zero or more results. |
| `sh:conformanceDisallows` | `ConformanceDisallows` | Absent means the default set (Violation, Warning, Info); an explicit set is non-empty. |
| `sh:shapesGraphWellFormed` | `ValidationReport::shapes_graph_well_formed` | `None` when the processor did not say. |
| `sh:nodeAssignmentCount`, `sh:assignment` | `ShapeAssignments` | Pairs are distinct; a count next to a list equals its length. |

`sh:Debug` and `sh:Trace` results never fail the default set. An explicit set
may name any severity, including application-defined IRIs:

```rust
use iri_rfc3987::Iri;
use shacl_report_model::{ConformanceDisallows, Severity};

let custom = Severity::Custom(Iri::parse("https://example.org/Blocker").unwrap().into());
let set = ConformanceDisallows::explicit([Severity::Violation, custom.clone()]).unwrap();
assert!(set.disallows(&custom));
assert!(!set.disallows(&Severity::Warning));
assert!(ConformanceDisallows::explicit([]).is_err());
```

## Validation result

`ValidationResult` models `sh:ValidationResult`. Its constructor takes the three
properties SHACL requires of every result: `sh:focusNode`, `sh:resultSeverity`
and `sh:sourceConstraintComponent`. The single-valued optional properties
`sh:resultPath`, `sh:value`, `sh:sourceShape` and `sh:sourceConstraint` are set
with `with_*` methods.

`sh:resultMessage` values are held by `ResultMessages`. They must be
`xsd:string`, `rdf:langString`, `rdf:dirLangString` or `rdf:HTML` literals, and
no two may share a language tag (compared case-insensitively; untagged messages
share one slot), following the SHACL 1.2 recommendation.

`sh:detail` nests further results. Nesting is limited to
`ValidationResult::MAX_DETAIL_DEPTH` levels, and details do not decide
`sh:conforms`.

## Shape assignments

SHACL 1.2 lets a report state how many shape-to-focus-node assignments its
targets produced and list them. `ShapeAssignment` is disjoint from
`ValidationResult` and carries exactly one focus node and one shape.
