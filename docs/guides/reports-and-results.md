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
the same literal appears once.

Two messages may share a language tag. SHACL 1.2 Core says there "should not
be two values with the same language tag", but it also requires results to have
"exactly these messages" that their shape declares. A shape with two messages
in one language therefore gives its results both, and the model accepts them.
`ResultMessages::for_language` returns the first message in a language.

`sh:detail` nests further results. Nesting is limited to
`ValidationResult::MAX_DETAIL_DEPTH` levels, and details do not decide
`sh:conforms`.

## Your own term type

`ValidationReport<T>`, `ValidationResult<T>`, `ShapeAssignment<T>` and
`ShapeAssignments<T>` default to `rdf_structural_model::Term`. An application
with its own RDF terms implements `ReportTerm` for its term type and names the
types it uses for path predicates, source shapes and messages. `ShapeTerm` and
`MessageTerm` answer what the constructors and decoders must check: whether a
term can identify a shape, and a message's datatype and language tag.

The model never asks a term for its text. A term type can therefore hold a
reference to a very large literal that is stored elsewhere:

```rust
use iri_rfc3987::Iri;
use shacl_report_model::{
    ConformanceDisallows, MessageTerm, ReportTerm, Severity, ShapeTerm, ValidationReport,
    ValidationResult,
};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum MyTerm {
    Iri(Iri<String>),
    Text(String),
    StoredLiteral { digest: [u8; 32], datatype: Iri<String> },
}

impl ReportTerm for MyTerm {
    type Iri = Iri<String>;
    type Shape = Self;
    type Message = Self;
}

impl ShapeTerm for MyTerm {
    fn is_iri_or_blank_node(&self) -> bool {
        matches!(self, Self::Iri(_))
    }
}

impl MessageTerm for MyTerm {
    fn message_datatype(&self) -> Option<&str> {
        match self {
            Self::Iri(_) => None,
            Self::Text(_) => Some("http://www.w3.org/2001/XMLSchema#string"),
            Self::StoredLiteral { datatype, .. } => Some(datatype.as_str()),
        }
    }

    fn message_language(&self) -> Option<&str> {
        None
    }
}

let iri = |text: &str| -> Iri<String> { Iri::parse(text).unwrap().into() };
let result = ValidationResult::new(
    MyTerm::Iri(iri("https://example.org/report.pdf")),
    Severity::Violation,
    iri("http://www.w3.org/ns/shacl#DatatypeConstraintComponent"),
)
.with_value(MyTerm::StoredLiteral {
    digest: [7; 32],
    datatype: iri("https://example.org/pdf"),
})
.try_with_source_shape(MyTerm::Iri(iri("https://example.org/DocumentShape")))
.unwrap()
.try_with_message(MyTerm::Text("not a text document".to_owned()))
.unwrap();
assert!(result.clone().try_with_source_shape(MyTerm::Text("x".to_owned())).is_err());

let report = ValidationReport::new(vec![result], ConformanceDisallows::Default);
assert!(!report.conforms());
```

Rust does not apply the default term type when an expression contains no term.
Write `<ValidationReport>::new(vec![], ...)` or annotate the variable there.

## Shape assignments

SHACL 1.2 lets a report state how many shape-to-focus-node assignments its
targets produced and list them. `ShapeAssignment` is disjoint from
`ValidationResult` and carries exactly one focus node and one shape.
