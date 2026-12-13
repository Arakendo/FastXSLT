use super::{InvocationControl, ResultAttribute, ResultNode, SemanticResult, serialize_xml};

#[test]
fn serializer_uses_the_predefined_xml_prefix_without_a_namespace_declaration() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "out".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: vec![ResultAttribute {
                name: crate::xml::quick_xml_experiment::ExpandedName {
                    namespace: Some("http://www.w3.org/XML/1998/namespace".to_owned()),
                    local: "lang".to_owned(),
                },
                value: "en".to_owned(),
            }],
            children: Vec::new(),
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xml".to_owned()),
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

    let serialized = serialize_xml(
        &result,
        &settings,
        "predefined-xml-prefix",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("serialize an XML-namespaced attribute without an authored binding");

    assert_eq!(serialized, "<out xml:lang=\"en\"></out>");
}

#[test]
fn namespaced_element_names_use_retained_bindings_and_undeclare_defaults() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: Some("urn:prefixed".to_owned()),
                local: "root".to_owned(),
            },
            namespaces: vec![
                crate::xml::quick_xml_experiment::NamespaceBinding {
                    prefix: Some("p".to_owned()),
                    namespace: "urn:prefixed".to_owned(),
                },
                crate::xml::quick_xml_experiment::NamespaceBinding {
                    prefix: None,
                    namespace: "urn:default".to_owned(),
                },
            ]
            .into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Element {
                name: crate::xml::quick_xml_experiment::ExpandedName {
                    namespace: None,
                    local: "child".to_owned(),
                },
                namespaces: Vec::new().into(),
                attributes: Vec::new(),
                children: Vec::new(),
            }],
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xml".to_owned()),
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
        indent: None,
    };

    let mut control = InvocationControl::unbounded();
    let serialized = serialize_xml(&result, &settings, "namespaced", 4_096, &mut control)
        .expect("serialize retained namespace bindings");

    assert_eq!(
        serialized,
        "<p:root xmlns:p=\"urn:prefixed\" xmlns=\"urn:default\"><child xmlns=\"\"></child></p:root>"
    );
}
