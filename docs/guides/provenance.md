---
title: Provenance and conformance claims
permalink: /provenance/
nav_order: 3
grapharch:
  subject: urn:shacl-report-model:guide:provenance
---

# Provenance and conformance claims

## Activities and agents

SHACL 1.2 declares `sh:ShaclActivity`, "an activity during which SHACL
processing takes place", and `sh:ShaclAgent`, "an agent that bears
responsibility for a SHACL activity taking place". `ShaclActivity` records the
graphs it used through `sh:usedDataGraph`, `sh:usedShapesGraph` and
`sh:usedRulesGraph`:

```rust
use iri_rfc3987::Iri;
use rdf_structural_model::Subject;
use shacl_report_model::{ShaclActivity, UsedGraphRole};

let node = |text: &str| Subject::Iri(Iri::parse(text).unwrap().into());
let run = ShaclActivity::new(node("https://example.org/run/7"))
    .try_with_used_graph(UsedGraphRole::Data, node("https://example.org/data"))
    .and_then(|run| run.try_with_used_graph(UsedGraphRole::Shapes, node("https://example.org/shapes")))
    .unwrap();
assert_eq!(run.used_graphs(UsedGraphRole::Shapes).len(), 1);
assert!(run
    .clone()
    .try_with_used_graph(UsedGraphRole::Data, node("https://example.org/data"))
    .is_err());
```

How an activity links to its report and agent is left to SHACL 1.2 Profiling;
the Core draft defines no such property, so the model holds none.

## Conformance claims

`ConformsToShapesGraph` records `sh:conformsToShapesGraph`, a data graph's
claim that it conforms to a shapes graph. It is a statement about graphs, not
part of a report; checking it means validating the data graph.
