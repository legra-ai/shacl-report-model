//! The encodings of reports over the default term type do not change.
//!
//! Both constants were written by version 0.0.4, before reports became generic
//! over their term type.

mod common;

use common::full_report;
use shacl_report_model::ValidationReport;

const JSON: &str = concat!(
    r#"{"conforms":false,"results":[{"focus_node":{"Iri":"https://example.org/alice"},"result_s"#,
    r#"everity":"Violation","source_constraint_component":"http://www.w3.org/ns/shacl#MinCountC"#,
    r#"onstraintComponent","result_path":{"Sequence":[{"Predicate":"https://example.org/address"#,
    r#""},{"Inverse":{"Predicate":"https://example.org/city"}}]},"value":{"Literal":{"lexical":"#,
    r#""twenty two","metadata":{"datatype":"http://www.w3.org/1999/02/22-rdf-syntax-ns#langStri"#,
    r#"ng","facets":{"Language":"en"}}}},"source_shape":{"Iri":"https://example.org/PersonShape"#,
    r#""},"source_constraint":{"Iri":"https://example.org/constraint"},"result_messages":[{"lex"#,
    r#"ical":"plain","metadata":{"datatype":"http://www.w3.org/2001/XMLSchema#string","facets":"#,
    r#""None"}},{"lexical":"English","metadata":{"datatype":"http://www.w3.org/1999/02/22-rdf-s"#,
    r#"yntax-ns#langString","facets":{"Language":"en"}}}],"details":[{"focus_node":{"Iri":"http"#,
    r#"s://example.org/alice"},"result_severity":"Info","source_constraint_component":"http://w"#,
    r#"ww.w3.org/ns/shacl#MinCountConstraintComponent","result_path":null,"value":{"Literal":{""#,
    r#"lexical":"nested","metadata":{"datatype":"http://www.w3.org/2001/XMLSchema#string","face"#,
    r#"ts":"None"}}},"source_shape":{"BlankNode":{"scope":"urn:scope","label":"detail-shape"}},"#,
    r#""source_constraint":null,"result_messages":[],"details":[]}]},{"focus_node":{"Iri":"http"#,
    r#"s://example.org/alice"},"result_severity":{"Custom":"https://example.org/Notice"},"sourc"#,
    r#"e_constraint_component":"http://www.w3.org/ns/shacl#MinCountConstraintComponent","result"#,
    r#"_path":null,"value":null,"source_shape":null,"source_constraint":null,"result_messages":"#,
    r#"[],"details":[]}],"conformance_disallows":["Violation","Warning"],"shapes_graph_well_for"#,
    r#"med":true,"shape_assignments":{"node_assignment_count":2,"assignments":[{"focus_node":{""#,
    r#"Iri":"https://example.org/alice"},"source_shape":{"Iri":"https://example.org/PersonShape"#,
    r#""}},{"focus_node":{"Iri":"https://example.org/bob"},"source_shape":{"BlankNode":{"scope""#,
    r#":"urn:scope","label":"anonymous-shape"}}}]}}"#,
);

const POSTCARD_HEX: &str = concat!(
    r#"0002001968747470733a2f2f6578616d706c652e6f72672f616c6963650036687474703a2f2f7777772e7733"#,
    r#"2e6f72672f6e732f736861636c234d696e436f756e74436f6e73747261696e74436f6d706f6e656e74010102"#,
    r#"001b68747470733a2f2f6578616d706c652e6f72672f6164647265737303001868747470733a2f2f6578616d"#,
    r#"706c652e6f72672f6369747901020a7477656e74792074776f35687474703a2f2f7777772e77332e6f72672f"#,
    r#"313939392f30322f32322d7264662d73796e7461782d6e73236c616e67537472696e670102656e01001f6874"#,
    r#"7470733a2f2f6578616d706c652e6f72672f506572736f6e536861706501001e68747470733a2f2f6578616d"#,
    r#"706c652e6f72672f636f6e73747261696e740205706c61696e27687474703a2f2f7777772e77332e6f72672f"#,
    r#"323030312f584d4c536368656d6123737472696e670007456e676c69736835687474703a2f2f7777772e7733"#,
    r#"2e6f72672f313939392f30322f32322d7264662d73796e7461782d6e73236c616e67537472696e670102656e"#,
    r#"01001968747470733a2f2f6578616d706c652e6f72672f616c6963650236687474703a2f2f7777772e77332e"#,
    r#"6f72672f6e732f736861636c234d696e436f756e74436f6e73747261696e74436f6d706f6e656e7400010206"#,
    r#"6e657374656427687474703a2f2f7777772e77332e6f72672f323030312f584d4c536368656d612373747269"#,
    r#"6e670001010975726e3a73636f70650c64657461696c2d7368617065000000001968747470733a2f2f657861"#,
    r#"6d706c652e6f72672f616c696365051a68747470733a2f2f6578616d706c652e6f72672f4e6f746963653668"#,
    r#"7474703a2f2f7777772e77332e6f72672f6e732f736861636c234d696e436f756e74436f6e73747261696e74"#,
    r#"436f6d706f6e656e740000000000000200010101010202001968747470733a2f2f6578616d706c652e6f7267"#,
    r#"2f616c696365001f68747470733a2f2f6578616d706c652e6f72672f506572736f6e53686170650017687474"#,
    r#"70733a2f2f6578616d706c652e6f72672f626f62010975726e3a73636f70650f616e6f6e796d6f75732d7368"#,
    r#"617065"#,
);

#[test]
fn json_is_byte_identical() {
    assert_eq!(serde_json::to_string(&full_report()).unwrap(), JSON);
    assert_eq!(
        serde_json::from_str::<ValidationReport>(JSON).unwrap(),
        full_report()
    );
}

#[test]
fn postcard_is_byte_identical() {
    let expected: Vec<u8> = POSTCARD_HEX
        .as_bytes()
        .as_chunks::<2>()
        .0
        .iter()
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect();
    assert_eq!(postcard::to_allocvec(&full_report()).unwrap(), expected);
    assert_eq!(
        postcard::from_bytes::<ValidationReport>(&expected).unwrap(),
        full_report()
    );
}
