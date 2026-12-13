//! XHTML output method selection and serialization of semantic results.

use super::{
    FailureCategory, InvocationControl, ResultAttribute, ResultNode, SemanticResult, serialize_xml,
};

#[test]
fn absent_method_selects_xhtml_for_an_xhtml_html_document_element() {
    let xhtml_name = |local: &str| crate::xml::quick_xml_experiment::ExpandedName {
        namespace: Some("http://www.w3.org/1999/xhtml".to_owned()),
        local: local.to_owned(),
    };
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: xhtml_name("html"),
            namespaces: vec![crate::xml::quick_xml_experiment::NamespaceBinding {
                prefix: None,
                namespace: "http://www.w3.org/1999/xhtml".to_owned(),
            }]
            .into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Element {
                name: xhtml_name("br"),
                namespaces: Vec::new().into(),
                attributes: Vec::new(),
                children: Vec::new(),
            }],
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: None,
        version: None,
        html_version: None,
        encoding: None,
        media_type: None,
        doctype_system: None,
        doctype_public: None,
        include_content_type: None,
        escape_uri_attributes: None,
        byte_order_mark: None,
        normalization_form: None,
        character_map: Vec::new(),
        undeclare_prefixes: None,
        standalone: None,
        suppress_indentation_elements: Vec::new(),
        cdata_section_elements: Vec::new(),
        omit_xml_declaration: false,
        indent: None,
    };

    let serialized = serialize_xml(
        &result,
        &settings,
        "inferred-xhtml",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("infer XHTML from the expanded name of the document element");

    assert_eq!(
        serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><html xmlns=\"http://www.w3.org/1999/xhtml\"><br /></html>"
    );
}

#[test]
fn xhtml_content_type_replaces_an_existing_meta_without_mutating_result_content() {
    let xhtml_name = |local: &str| crate::xml::quick_xml_experiment::ExpandedName {
        namespace: Some("http://www.w3.org/1999/xhtml".to_owned()),
        local: local.to_owned(),
    };
    let attribute = |local: &str, value: &str| ResultAttribute {
        name: crate::xml::quick_xml_experiment::ExpandedName {
            namespace: None,
            local: local.to_owned(),
        },
        value: value.to_owned(),
    };
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: xhtml_name("head"),
            namespaces: vec![crate::xml::quick_xml_experiment::NamespaceBinding {
                prefix: None,
                namespace: "http://www.w3.org/1999/xhtml".to_owned(),
            }]
            .into(),
            attributes: Vec::new(),
            children: vec![
                ResultNode::Element {
                    name: xhtml_name("meta"),
                    namespaces: Vec::new().into(),
                    attributes: vec![
                        attribute("http-equiv", "Content-Type"),
                        attribute("media-type", "stale/type"),
                    ],
                    children: Vec::new(),
                },
                ResultNode::Text("authored head text".to_owned()),
            ],
        }],
    };
    let mut settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xhtml".to_owned()),
        version: None,
        html_version: None,
        encoding: Some("UTF-8".to_owned()),
        media_type: Some("application/example+xml".to_owned()),
        doctype_system: None,
        doctype_public: None,
        include_content_type: Some(true),
        escape_uri_attributes: None,
        byte_order_mark: None,
        normalization_form: None,
        character_map: Vec::new(),
        undeclare_prefixes: None,
        standalone: None,
        suppress_indentation_elements: Vec::new(),
        cdata_section_elements: Vec::new(),
        omit_xml_declaration: true,
        indent: Some(false),
    };

    let serialized = serialize_xml(
        &result,
        &settings,
        "xhtml-content-type",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("replace XHTML content-type metadata");
    assert_eq!(
        serialized,
        "<head xmlns=\"http://www.w3.org/1999/xhtml\"><meta http-equiv=\"Content-Type\" content=\"application/example+xml; charset=UTF-8\" />authored head text</head>"
    );

    settings.include_content_type = Some(false);
    let retained = serialize_xml(
        &result,
        &settings,
        "xhtml-content-type-disabled",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("retain authored metadata when content-type handling is disabled");
    assert!(retained.contains("media-type=\"stale/type\""));
    assert!(!retained.contains("content=\"application/example+xml"));
}

#[test]
fn xml_compatible_xhtml_output_honors_explicit_declaration_omission() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: Some("http://www.w3.org/1999/xhtml".to_owned()),
                local: "out".to_owned(),
            },
            namespaces: vec![crate::xml::quick_xml_experiment::NamespaceBinding {
                prefix: None,
                namespace: "http://www.w3.org/1999/xhtml".to_owned(),
            }]
            .into(),
            attributes: Vec::new(),
            children: Vec::new(),
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xhtml".to_owned()),
        version: None,
        html_version: None,
        encoding: None,
        media_type: None,
        doctype_system: None,
        doctype_public: None,
        include_content_type: None,
        escape_uri_attributes: None,
        byte_order_mark: None,
        normalization_form: None,
        character_map: Vec::new(),
        undeclare_prefixes: None,
        standalone: None,
        suppress_indentation_elements: Vec::new(),
        cdata_section_elements: Vec::new(),
        omit_xml_declaration: true,
        indent: Some(false),
    };
    let mut control = InvocationControl::unbounded();

    let serialized = serialize_xml(&result, &settings, "xhtml", 4_096, &mut control)
        .expect("serialize XML-compatible XHTML result");

    assert_eq!(
        serialized,
        "<out xmlns=\"http://www.w3.org/1999/xhtml\"></out>"
    );
}

#[test]
fn xhtml_doctype_bytes_are_bounded_with_the_rest_of_serialization() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: Some("http://www.w3.org/1999/xhtml".to_owned()),
                local: "html".to_owned(),
            },
            namespaces: vec![crate::xml::quick_xml_experiment::NamespaceBinding {
                prefix: None,
                namespace: "http://www.w3.org/1999/xhtml".to_owned(),
            }]
            .into(),
            attributes: Vec::new(),
            children: Vec::new(),
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xhtml".to_owned()),
        version: None,
        html_version: None,
        encoding: None,
        media_type: None,
        doctype_system: Some("out.dtd".to_owned()),
        doctype_public: None,
        include_content_type: None,
        escape_uri_attributes: None,
        byte_order_mark: None,
        normalization_form: None,
        character_map: Vec::new(),
        undeclare_prefixes: None,
        standalone: None,
        suppress_indentation_elements: Vec::new(),
        cdata_section_elements: Vec::new(),
        omit_xml_declaration: true,
        indent: Some(false),
    };
    let expected =
        "<!DOCTYPE html SYSTEM \"out.dtd\"><html xmlns=\"http://www.w3.org/1999/xhtml\"></html>";
    let serialized = serialize_xml(
        &result,
        &settings,
        "bounded-doctype",
        expected.len(),
        &mut InvocationControl::unbounded(),
    )
    .expect("serialize a DOCTYPE at the exact byte limit");
    assert_eq!(serialized, expected);

    let failure = serialize_xml(
        &result,
        &settings,
        "bounded-doctype",
        expected.len() - 1,
        &mut InvocationControl::unbounded(),
    )
    .expect_err("DOCTYPE bytes must not bypass the serialized result limit");
    assert_eq!(failure.code, "FXSR0002");
    assert_eq!(failure.category, FailureCategory::Limit);
}
