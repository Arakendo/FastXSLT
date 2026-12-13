//! HTML output method selection and serialization of semantic results.

use super::{
    InvocationControl, ResultAttribute, ResultNode, SemanticResult, serialize_xml,
    serialize_xml_bytes,
};

#[test]
fn absent_output_declaration_infers_html_from_an_unnamespaced_html_root() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "html".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: Vec::new(),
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

    let mut control = InvocationControl::unbounded();
    let actual = serialize_xml(&result, &settings, "html-result", 4_096, &mut control)
        .expect("the standard adaptive method should select HTML");

    assert_eq!(actual, "<html></html>");
}

fn unnamespaced_result_attribute(local: &str, value: &str) -> ResultAttribute {
    ResultAttribute {
        name: crate::xml::quick_xml_experiment::ExpandedName {
            namespace: None,
            local: local.to_owned(),
        },
        value: value.to_owned(),
    }
}

fn unnamespaced_result_element(
    local: &str,
    attributes: Vec<ResultAttribute>,
    children: Vec<ResultNode>,
) -> ResultNode {
    ResultNode::Element {
        name: crate::xml::quick_xml_experiment::ExpandedName {
            namespace: None,
            local: local.to_owned(),
        },
        namespaces: Vec::new().into(),
        attributes,
        children,
    }
}

#[test]
fn legacy_html_serialization_accepts_a_general_nested_result_tree() {
    let result = SemanticResult {
        children: vec![unnamespaced_result_element(
            "html",
            Vec::new(),
            vec![unnamespaced_result_element(
                "body",
                Vec::new(),
                vec![unnamespaced_result_element(
                    "section",
                    vec![
                        unnamespaced_result_attribute("data-kind", "general"),
                        unnamespaced_result_attribute("data-expression", "<bar>"),
                        unnamespaced_result_attribute("data-lines", "x\ny"),
                        unnamespaced_result_attribute("data-template", "&{color}; &other"),
                    ],
                    vec![
                        unnamespaced_result_element(
                            "p",
                            Vec::new(),
                            vec![ResultNode::Text("A & B".to_owned())],
                        ),
                        unnamespaced_result_element(
                            "A",
                            vec![unnamespaced_result_attribute("HREF", "\"'<&{café")],
                            Vec::new(),
                        ),
                        unnamespaced_result_element(
                            "input",
                            vec![unnamespaced_result_attribute("CHECKED", "checked")],
                            vec![ResultNode::Text("void child".to_owned())],
                        ),
                    ],
                )],
            )],
        )],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("html".to_owned()),
        version: Some("4.01".to_owned()),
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

    let mut control = InvocationControl::unbounded();
    let actual = serialize_xml(&result, &settings, "general-html", 4_096, &mut control)
        .expect("serialize a general HTML result tree");

    assert_eq!(
        actual,
        "<html><body><section data-kind=\"general\" data-expression=\"<bar>\" data-lines=\"x\ny\" data-template=\"&{color}; &amp;other\"><p>A &amp; B</p><A HREF=\"%22'<&{caf%C3%A9\"></A><input CHECKED>void child</section></body></html>"
    );
}

#[test]
fn legacy_html_serialization_keeps_boolean_attributes_quoted_on_foreign_elements() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: Some("urn:foreign".to_owned()),
                local: "input".to_owned(),
            },
            namespaces: vec![crate::xml::quick_xml_experiment::NamespaceBinding {
                prefix: None,
                namespace: "urn:foreign".to_owned(),
            }]
            .into(),
            attributes: vec![
                unnamespaced_result_attribute("checked", "checked"),
                unnamespaced_result_attribute("title", "<&{"),
            ],
            children: Vec::new(),
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("html".to_owned()),
        version: Some("4.0".to_owned()),
        html_version: Some("4.0".to_owned()),
        encoding: None,
        media_type: None,
        doctype_system: None,
        doctype_public: None,
        include_content_type: Some(false),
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
        "foreign-html-boolean",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("serialize a foreign element through the legacy HTML method");

    assert_eq!(
        serialized,
        "<input xmlns=\"urn:foreign\" checked=\"checked\" title=\"&lt;&amp;{\"></input>"
    );
}

#[test]
fn legacy_html_serialization_minimizes_only_valid_boolean_element_attribute_pairs() {
    let result = SemanticResult {
        children: vec![
            unnamespaced_result_element(
                "input",
                vec![unnamespaced_result_attribute("checked", "checked")],
                Vec::new(),
            ),
            unnamespaced_result_element(
                "link",
                vec![unnamespaced_result_attribute("checked", "checked")],
                Vec::new(),
            ),
        ],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("html".to_owned()),
        version: Some("4.0".to_owned()),
        html_version: Some("4.0".to_owned()),
        encoding: None,
        media_type: None,
        doctype_system: None,
        doctype_public: None,
        include_content_type: Some(false),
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
        "html-boolean-pairs",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("serialize HTML boolean attributes");

    assert_eq!(serialized, "<input checked><link checked=\"checked\">");
}

#[test]
fn legacy_html_serialization_recognizes_uppercase_script_and_void_elements() {
    let element = |local: &str, children: Vec<ResultNode>| ResultNode::Element {
        name: crate::xml::quick_xml_experiment::ExpandedName {
            namespace: None,
            local: local.to_owned(),
        },
        namespaces: Vec::new().into(),
        attributes: Vec::new(),
        children,
    };
    let result = SemanticResult {
        children: vec![element(
            "HTML",
            vec![
                element(
                    "HEAD",
                    vec![element(
                        "SCRIPT",
                        vec![
                            ResultNode::Text("if (a < b && c > d) {}".to_owned()),
                            element("embedded", vec![ResultNode::Text("a < b".to_owned())]),
                        ],
                    )],
                ),
                element(
                    "BODY",
                    vec![
                        element("basefont", Vec::new()),
                        element("frame", Vec::new()),
                        element("isindex", Vec::new()),
                    ],
                ),
            ],
        )],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("html".to_owned()),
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

    let mut control = InvocationControl::unbounded();
    let actual = serialize_xml(&result, &settings, "uppercase-html", 4_096, &mut control)
        .expect("serialize bounded uppercase HTML");

    assert_eq!(
        actual,
        "<HTML><HEAD><meta http-equiv=\"Content-Type\" content=\"text/html; charset=UTF-8\"><SCRIPT>if (a < b && c > d) {}<embedded>a < b</embedded></SCRIPT></HEAD><BODY><basefont><frame><isindex></BODY></HTML>"
    );
}

#[test]
fn legacy_html_serialization_admits_one_bare_uri_link() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "HTML".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Element {
                name: crate::xml::quick_xml_experiment::ExpandedName {
                    namespace: None,
                    local: "a".to_owned(),
                },
                namespaces: Vec::new().into(),
                attributes: vec![ResultAttribute {
                    name: crate::xml::quick_xml_experiment::ExpandedName {
                        namespace: None,
                        local: "href".to_owned(),
                    },
                    value: "/cgi-bin/app?p_parm1=Out1".to_owned(),
                }],
                children: Vec::new(),
            }],
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("html".to_owned()),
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

    let mut control = InvocationControl::unbounded();
    let actual = serialize_xml(&result, &settings, "bare-html-link", 4_096, &mut control)
        .expect("serialize bounded bare link document");

    assert_eq!(
        actual,
        "<HTML><a href=\"/cgi-bin/app?p_parm1=Out1\"></a></HTML>"
    );
}

#[test]
fn html_output_allows_a_doctype_before_multiple_top_level_elements() {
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
        children: vec![element("html"), element("aside")],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("html".to_owned()),
        version: Some("4.0".to_owned()),
        html_version: Some("4.0".to_owned()),
        encoding: None,
        media_type: None,
        doctype_system: Some("result.dtd".to_owned()),
        doctype_public: None,
        include_content_type: Some(false),
        escape_uri_attributes: None,
        byte_order_mark: None,
        normalization_form: None,
        character_map: Vec::new(),
        undeclare_prefixes: None,
        standalone: Some("yes".to_owned()),
        suppress_indentation_elements: Vec::new(),
        cdata_section_elements: Vec::new(),
        omit_xml_declaration: true,
        indent: None,
    };

    let serialized = serialize_xml(
        &result,
        &settings,
        "html-multiple-roots",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("HTML output parameters should not impose XML document constraints");

    assert_eq!(
        serialized,
        "<!DOCTYPE html SYSTEM \"result.dtd\"><html></html><aside></aside>"
    );
}

#[test]
fn html_output_uses_html_as_the_doctype_name_for_a_non_html_first_element() {
    let result = SemanticResult {
        children: vec![unnamespaced_result_element("area", Vec::new(), Vec::new())],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("html".to_owned()),
        version: Some("4.0".to_owned()),
        html_version: Some("4.0".to_owned()),
        encoding: None,
        media_type: None,
        doctype_system: Some("system".to_owned()),
        doctype_public: Some("public".to_owned()),
        include_content_type: Some(false),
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
        "html-doctype-name",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("serialize a legacy HTML DOCTYPE independently of the result root name");

    assert_eq!(
        serialized,
        "<!DOCTYPE html PUBLIC \"public\" \"system\"><area>"
    );
}

#[test]
fn html_output_emits_a_public_identifier_without_a_system_identifier() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "HTML".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: Vec::new(),
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("html".to_owned()),
        version: None,
        html_version: None,
        encoding: None,
        media_type: None,
        doctype_system: None,
        doctype_public: Some("-//W3C//DTD HTML 4.0 Transitional//EN".to_owned()),
        include_content_type: Some(false),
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
        "html-public-only-doctype",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("HTML permits a public-only DOCTYPE");

    assert_eq!(
        serialized,
        "<!DOCTYPE html PUBLIC \"-//W3C//DTD HTML 4.0 Transitional//EN\"><HTML></HTML>"
    );
}

#[test]
fn legacy_html_content_type_reports_the_physical_encoding() {
    let element = |local: &str, children: Vec<ResultNode>| ResultNode::Element {
        name: crate::xml::quick_xml_experiment::ExpandedName {
            namespace: None,
            local: local.to_owned(),
        },
        namespaces: Vec::new().into(),
        attributes: Vec::new(),
        children,
    };
    let result = SemanticResult {
        children: vec![element(
            "HTML",
            vec![element("HEAD", Vec::new()), element("BODY", Vec::new())],
        )],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("html".to_owned()),
        version: None,
        html_version: None,
        encoding: Some("SHIFT_JIS".to_owned()),
        media_type: None,
        doctype_system: None,
        doctype_public: None,
        include_content_type: None,
        escape_uri_attributes: None,
        byte_order_mark: Some(false),
        normalization_form: None,
        character_map: Vec::new(),
        undeclare_prefixes: None,
        standalone: None,
        suppress_indentation_elements: Vec::new(),
        cdata_section_elements: Vec::new(),
        omit_xml_declaration: false,
        indent: Some(false),
    };

    let bytes = serialize_xml_bytes(
        &result,
        &settings,
        "bounded-legacy-html-encoding",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("HTML metadata should describe the selected physical encoding");
    let (decoded, had_errors) = encoding_rs::SHIFT_JIS.decode_without_bom_handling(&bytes);
    assert!(!had_errors);
    assert_eq!(
        decoded,
        "<HTML><HEAD><meta http-equiv=\"Content-Type\" content=\"text/html; charset=SHIFT_JIS\"></HEAD><BODY></BODY></HTML>"
    );
}
