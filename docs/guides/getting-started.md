---
title: Getting started
permalink: /getting-started/
nav_order: 1
grapharch:
  subject: urn:shacl-report-model:guide:getting-started
---

# Getting started

Add the crate together with the two models whose types it uses:

```toml
[dependencies]
iri-rfc3987 = "0.3"
rdf-structural-model = "0.7"
shacl-report-model = "0.0"
```

A validator builds one `ValidationResult` per problem and collects them into a
`ValidationReport`. The report derives `sh:conforms`:

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::{Literal, Subject, Term};
use shacl_report_model::{
    ConformanceDisallows, Severity, ShaclPath, ValidationReport, ValidationResult,
};

let iri = |text: &str| -> Iri<String> { Iri::parse(text).unwrap().into() };
let result = ValidationResult::new(
    Term::iri(iri("https://example.org/alice")),
    Severity::Violation,
    iri("http://www.w3.org/ns/shacl#DatatypeConstraintComponent"),
)
.with_result_path(ShaclPath::Predicate(iri("https://example.org/age")))
.with_value(Term::literal(Literal::string("twenty two")))
.with_source_shape(Subject::Iri(iri("https://example.org/PersonShape")))
.try_with_message(Literal::string("age must be an integer"))
.unwrap();

let report = ValidationReport::new(vec![result], ConformanceDisallows::Default);
assert!(!report.conforms());
assert_eq!(report.disallowed_results().count(), 1);
```

Every value serializes with Serde. Decoding runs the same checks as the
constructors, so a stored report whose `conforms` disagrees with its results
fails to decode.
