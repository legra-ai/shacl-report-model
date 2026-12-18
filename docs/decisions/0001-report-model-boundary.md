# 0001: Report model boundary

## Decision

`shacl-report-model` holds the SHACL validation report vocabulary as typed
values. A report is produced by a validation run, not declared in a shapes
graph, so it lives beside `shacl-structural-model` rather than inside it.

- Shared types are reused, never duplicated: `Severity` and `ShaclPath` come
  from `shacl-structural-model`; `Term`, `Subject` and `Literal` come from
  `rdf-structural-model`.
- The crate owns no parser, graph store or validator.
- `sh:conforms` is derived from the results and the conformance-disallow set;
  decoding rejects a disagreeing stored value.
- SHACL 1.2 terms are always in scope and follow the current Core editor's
  draft until a dated draft restates them.
