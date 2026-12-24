# shacl-report-model

[![crates.io](https://img.shields.io/crates/v/shacl-report-model.svg)](https://crates.io/crates/shacl-report-model)
[![Documentation](https://docs.rs/shacl-report-model/badge.svg)](https://docs.rs/shacl-report-model)
[![CI](https://github.com/legra-ai/shacl-report-model/actions/workflows/ci.yml/badge.svg)](https://github.com/legra-ai/shacl-report-model/actions/workflows/ci.yml)
[![License](https://img.shields.io/crates/l/shacl-report-model.svg)](https://github.com/legra-ai/shacl-report-model#license)

Typed SHACL validation reports for Rust applications.

The crate represents the SHACL 1.0 validation report vocabulary and its SHACL
1.2 additions: reports, results and their properties, the conformance-disallow
set, shape assignments, data-graph conformance claims, and the SHACL activity
and agent provenance classes. Severities, property paths and RDF terms are the
types of [`shacl-structural-model`](https://crates.io/crates/shacl-structural-model)
and [`rdf-structural-model`](https://crates.io/crates/rdf-structural-model).
Applications with their own RDF terms can use those instead.

It owns no RDF parser, graph store or validator. Constructors and decoding
enforce the report's own invariants, such as `sh:conforms` agreeing with the
results; they do not certify that a validator produced the right results.

## Start with a report

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::Term;
use shacl_report_model::{ConformanceDisallows, Severity, ValidationReport, ValidationResult};

let iri = |text: &str| Iri::parse(text).unwrap().into();
let warning = ValidationResult::new(
    Term::iri(iri("https://example.org/alice")),
    Severity::Warning,
    iri("http://www.w3.org/ns/shacl#MinCountConstraintComponent"),
);

let strict = ValidationReport::new(vec![warning.clone()], ConformanceDisallows::Default);
assert!(!strict.conforms());

let lenient = ValidationReport::new(
    vec![warning],
    ConformanceDisallows::explicit([Severity::Violation]).unwrap(),
);
assert!(lenient.conforms());
```

## Guides

- [Getting started](https://legra-ai.github.io/shacl-report-model/getting-started/)
- [Reports and results](https://legra-ai.github.io/shacl-report-model/reports-and-results/)
- [Provenance and conformance claims](https://legra-ai.github.io/shacl-report-model/provenance/)
- [Development and verification](https://legra-ai.github.io/shacl-report-model/development/)
- [Specification coverage](https://legra-ai.github.io/shacl-report-model/specification-coverage/)

The baseline is the [SHACL Recommendation](https://www.w3.org/TR/shacl/) and
the [SHACL 1.2 Core editor's draft](https://w3c.github.io/data-shapes/shacl12-core/).
See the [Rust API reference](https://docs.rs/shacl-report-model/latest/shacl_report_model/)
for type and method details.

## License

Licensed under Apache License, Version 2.0 or the MIT License, at your option.
