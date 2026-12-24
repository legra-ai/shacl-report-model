# 0001: Report model boundary

## Decision

`shacl-report-model` holds the SHACL validation report vocabulary as typed
values. A report is produced by a validation run, not declared in a shapes
graph, so it lives beside `shacl-structural-model` rather than inside it.

- Shared types are reused, never duplicated: `Severity` and `ShaclPath` come
  from `shacl-structural-model`; `Term`, `Subject` and `Literal` come from
  `rdf-structural-model`.
- Reports are generic over the term type, with `rdf_structural_model::Term` as
  the default, so an application can report a literal it stores elsewhere
  without loading it. The model asks a term only what its checks need and never
  for its text.
- The crate owns no parser, graph store or validator.
- `sh:conforms` is derived from the results and the conformance-disallow set;
  decoding rejects a disagreeing stored value.
- SHACL 1.2 terms are always in scope and follow the current Core editor's
  draft until a dated draft restates them.
