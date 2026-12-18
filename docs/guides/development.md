---
title: Development and verification
permalink: /development/
nav_order: 4
grapharch:
  subject: urn:shacl-report-model:guide:development
---

# Development and verification

Its maintained public contract is the current source, checked constructors, Serde implementations, examples and retained regression
suite. Automatic releases use the repository's existing tested patch pipeline;
minor and major releases require the owner's explicit instruction.

## Run the checks

Use the compiler pinned in `rust-toolchain.toml` and the separate formatter in
`rustfmt-toolchain`. Normal Git hooks run the pinned formatter and Clippy for
Rust changes.

```sh
cargo test --locked
cargo test --locked --doc
python3 scripts/test-package.py
python3 scripts/test_doc_guides.py
python3 scripts/test_specification_coverage.py
```

The package test builds an archive, verifies that the test and guide sources
ship, extracts it and runs its tests and doctests without reading test sources
from the checkout. Guide examples are included in the crate's doctest harness.
JSON/Postcard round trips cover every report value, and decode-rejection tests
encode unchecked mirrors to prove both decoders refuse what the constructors
refuse.

## Verify the documentation site

The shared GraphArch Pages workflow uses the latest published stable release.
Use that release for local publication checks:

```sh
grapharch build --offline --strict --output /tmp/shacl-report-docs -- .
python3 scripts/test_doc_guides.py --site /tmp/shacl-report-docs/site
python3 scripts/test_grapharch_pages.py
```

The source checks require stable guide routes, links from the overview, packaged
guide sources, and compile coverage for Rust examples. Generated-site checks
verify search entries, local links and fragments, and the absence of operational
notes and historical decision records from public navigation/search.

## Keep claims tied to evidence

A structural regression proves representation or checking, not that a
validator produced correct results. A consumer's execution tests establish its own
supported behavior. Keep these boundaries explicit in examples and reference
material, including for draft features that are at risk.
