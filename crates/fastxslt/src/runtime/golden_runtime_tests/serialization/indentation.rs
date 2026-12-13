use super::{InvocationControl, ResultNode, SemanticResult, serialize_xml};

#[test]
fn requested_indentation_formats_only_element_only_child_sequences() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "out".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![
                ResultNode::Element {
                    name: crate::xml::quick_xml_experiment::ExpandedName {
                        namespace: None,
                        local: "group".to_owned(),
                    },
                    namespaces: Vec::new().into(),
                    attributes: Vec::new(),
                    children: vec![ResultNode::Element {
                        name: crate::xml::quick_xml_experiment::ExpandedName {
                            namespace: None,
                            local: "item".to_owned(),
                        },
                        namespaces: Vec::new().into(),
                        attributes: Vec::new(),
                        children: vec![ResultNode::Text("value".to_owned())],
                    }],
                },
                ResultNode::Element {
                    name: crate::xml::quick_xml_experiment::ExpandedName {
                        namespace: None,
                        local: "mixed".to_owned(),
                    },
                    namespaces: Vec::new().into(),
                    attributes: Vec::new(),
                    children: vec![
                        ResultNode::Text("left".to_owned()),
                        ResultNode::Element {
                            name: crate::xml::quick_xml_experiment::ExpandedName {
                                namespace: None,
                                local: "em".to_owned(),
                            },
                            namespaces: Vec::new().into(),
                            attributes: Vec::new(),
                            children: Vec::new(),
                        },
                        ResultNode::Text("right".to_owned()),
                    ],
                },
            ],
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
        omit_xml_declaration: false,
        indent: Some(true),
    };

    let mut control = InvocationControl::unbounded();
    let serialized = serialize_xml(&result, &settings, "indented-result", 4_096, &mut control)
        .expect("bounded element-only indentation should serialize");

    assert_eq!(
        serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><out>\n  <group>\n    <item>value</item>\n  </group>\n  <mixed>left<em></em>right</mixed>\n</out>"
    );
}

#[test]
fn requested_indentation_separates_adjacent_top_level_elements_only() {
    let element = |local: &str| ResultNode::Element {
        name: crate::xml::quick_xml_experiment::ExpandedName {
            namespace: None,
            local: local.to_owned(),
        },
        namespaces: Vec::new().into(),
        attributes: Vec::new(),
        children: Vec::new(),
    };
    let result = SemanticResult {
        children: vec![
            ResultNode::Text("preserved ".to_owned()),
            element("one"),
            element("two"),
            ResultNode::Text(" preserved ".to_owned()),
            element("three"),
            element("four"),
        ],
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
        indent: Some(true),
    };

    let serialized = serialize_xml(
        &result,
        &settings,
        "top-level-indentation",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("bounded top-level indentation should serialize");

    assert_eq!(
        serialized,
        "preserved <one></one>\n<two></two> preserved <three></three>\n<four></four>"
    );
}
