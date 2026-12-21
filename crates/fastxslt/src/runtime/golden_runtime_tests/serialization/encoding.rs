//! Physical output encodings, character references, byte-order marks and byte limits.

use super::{
    FailureCategory, InvocationControl, ResultNode, SemanticResult, serialize_xml,
    serialize_xml_bytes,
};

#[test]
fn string_serialization_accepts_utf8_without_bom_and_rejects_bom_emission() {
    let result = SemanticResult {
        children: vec![ResultNode::Text("result".to_owned())],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xml".to_owned()),
        version: None,
        html_version: None,
        encoding: Some("UTF-8".to_owned()),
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
    let mut control = InvocationControl::unbounded();
    let serialized = serialize_xml(&result, &settings, "utf8", 4_096, &mut control)
        .expect("serialize UTF-8 without a byte-order mark");

    let mut bom_settings = settings;
    bom_settings.byte_order_mark = Some(true);
    let failure = serialize_xml(
        &result,
        &bom_settings,
        "utf8-bom",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect_err("the string lane must not pretend to emit byte metadata");

    assert_eq!(
        serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>result"
    );
    assert_eq!(failure.code, "FXSR1005");
    assert_eq!(failure.category, FailureCategory::Unsupported);
}

#[test]
fn byte_serialization_emits_bounded_iso_8859_1_with_character_references() {
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "out".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Text("ASCII result".to_owned())],
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xml".to_owned()),
        version: None,
        html_version: None,
        encoding: Some("ISO-8859-1".to_owned()),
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
    let mut control = InvocationControl::unbounded();
    let bytes = serialize_xml_bytes(&result, &settings, "latin1", 4_096, &mut control)
        .expect("serialize the bounded ASCII subset as ISO-8859-1 bytes");
    assert_eq!(
        bytes,
        b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><out>ASCII result</out>"
    );

    let non_ascii = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "out".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Text("é ‰".to_owned())],
        }],
    };
    let bytes = serialize_xml_bytes(
        &non_ascii,
        &settings,
        "latin1-non-ascii",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("Latin-1 content should be encoded directly and other text referenced");
    assert_eq!(
        bytes,
        b"<?xml version=\"1.0\" encoding=\"ISO-8859-1\"?><out>\xE9 &#x2030;</out>"
    );

    let mut html_settings = settings;
    html_settings.method = Some("html".to_owned());
    let greek = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "out".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Text("α".to_owned())],
        }],
    };
    let bytes = serialize_xml_bytes(
        &greek,
        &html_settings,
        "latin1-html",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("HTML content outside Latin-1 should use a numeric character reference");
    assert_eq!(bytes, b"<out>&#x3B1;</out>");
}

#[test]
fn byte_serialization_emits_bounded_legacy_multibyte_encodings() {
    let cases = [
        ("SHIFT_JIS", "日本語", encoding_rs::SHIFT_JIS),
        ("BIG5", "中文", encoding_rs::BIG5),
        ("ISO-2022-JP", "日本語", encoding_rs::ISO_2022_JP),
    ];

    for (label, content, decoder) in cases {
        let result = SemanticResult {
            children: vec![ResultNode::Element {
                name: crate::xml::quick_xml_experiment::ExpandedName {
                    namespace: None,
                    local: "out".to_owned(),
                },
                namespaces: Vec::new().into(),
                attributes: Vec::new(),
                children: vec![ResultNode::Text(content.to_owned())],
            }],
        };
        let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
            method: Some("xml".to_owned()),
            version: None,
            html_version: None,
            encoding: Some(label.to_owned()),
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
            "bounded-legacy-encoding",
            4_096,
            &mut InvocationControl::unbounded(),
        )
        .expect("representable legacy output should serialize");
        let (decoded, had_errors) = decoder.decode_without_bom_handling(&bytes);
        assert!(
            !had_errors,
            "{label} output must decode without replacement"
        );
        assert_eq!(
            decoded,
            format!("<?xml version=\"1.0\" encoding=\"{label}\"?><out>{content}</out>")
        );
    }

    let unrepresentable = SemanticResult {
        children: vec![ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "out".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Text("😀".to_owned())],
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xml".to_owned()),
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
    let failure = serialize_xml_bytes(
        &unrepresentable,
        &settings,
        "bounded-legacy-unrepresentable",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect_err("unrepresentable content must not be replaced silently");
    assert_eq!(failure.code, "FXSR1006");
}

#[test]
fn iso_8859_1_rejects_unrepresentable_literal_contexts() {
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xml".to_owned()),
        version: None,
        html_version: None,
        encoding: Some("ISO-8859-1".to_owned()),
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
    let unrepresentable_comment = SemanticResult {
        children: vec![ResultNode::Comment("infinity ∞".to_owned())],
    };
    let failure = serialize_xml_bytes(
        &unrepresentable_comment,
        &settings,
        "latin1-comment",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect_err("numeric references cannot preserve comment characters");
    assert_eq!(failure.code, "FXSR1006");

    let mut text_settings = settings;
    text_settings.method = Some("text".to_owned());
    text_settings.omit_xml_declaration = true;
    let literal_text = SemanticResult {
        children: vec![ResultNode::Text("¬two¬".to_owned())],
    };
    assert_eq!(
        serialize_xml_bytes(
            &literal_text,
            &text_settings,
            "latin1-text",
            4_096,
            &mut InvocationControl::unbounded(),
        )
        .expect("Latin-1 text output remains literal"),
        b"\xACtwo\xAC"
    );
    let unrepresentable_text = SemanticResult {
        children: vec![ResultNode::Text("∞".to_owned())],
    };
    let failure = serialize_xml_bytes(
        &unrepresentable_text,
        &text_settings,
        "latin1-text-unrepresentable",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect_err("text output cannot substitute an XML numeric reference");
    assert_eq!(failure.code, "FXSR1006");
}

#[test]
fn us_ascii_cdata_expansion_is_bounded_and_rejects_other_non_ascii_content() {
    let name = crate::xml::quick_xml_experiment::ExpandedName {
        namespace: Some("http://www.w3.org/1999/xhtml".to_owned()),
        local: "example".to_owned(),
    };
    let result = SemanticResult {
        children: vec![ResultNode::Element {
            name: name.clone(),
            namespaces: vec![crate::xml::quick_xml_experiment::NamespaceBinding {
                prefix: None,
                namespace: "http://www.w3.org/1999/xhtml".to_owned(),
            }]
            .into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Text("ç".to_owned())],
        }],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("xhtml".to_owned()),
        version: None,
        html_version: None,
        encoding: Some("US-ASCII".to_owned()),
        media_type: None,
        doctype_system: None,
        doctype_public: None,
        include_content_type: None,
        escape_uri_attributes: None,
        byte_order_mark: Some(false),
        normalization_form: Some("NFC".to_owned()),
        character_map: Vec::new(),
        undeclare_prefixes: None,
        standalone: None,
        suppress_indentation_elements: Vec::new(),
        cdata_section_elements: vec![name],
        omit_xml_declaration: false,
        indent: Some(false),
    };
    let bytes = serialize_xml_bytes(
        &result,
        &settings,
        "ascii-cdata",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("serialize bounded non-ASCII CDATA as US-ASCII");
    assert!(bytes.is_ascii());
    assert!(String::from_utf8_lossy(&bytes).contains("]]>&#xE7;<![CDATA["));

    serialize_xml_bytes(
        &result,
        &settings,
        "ascii-cdata-exact-limit",
        bytes.len(),
        &mut InvocationControl::unbounded(),
    )
    .expect("the exact final expanded-byte limit must pass");
    let failure = serialize_xml_bytes(
        &result,
        &settings,
        "ascii-cdata-short-limit",
        bytes.len() - 1,
        &mut InvocationControl::unbounded(),
    )
    .expect_err("the final expanded-byte limit must reject one byte less");
    assert_eq!(failure.code, "FXSR0002");

    let mut ordinary = settings;
    ordinary.cdata_section_elements.clear();
    let failure = serialize_xml_bytes(
        &result,
        &ordinary,
        "ascii-non-cdata",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect_err("non-ASCII outside the admitted CDATA shape must stay unsupported");
    assert_eq!(failure.code, "FXSR1009");
    assert_eq!(failure.category, FailureCategory::Unsupported);
    check_literal_cdata_markers(ordinary);
}

fn check_literal_cdata_markers(
    mut ordinary: crate::xslt::golden_semantics_experiment::OutputSettings,
) {
    ordinary.method = Some("xml".into());
    for marker in [
        ResultNode::Comment("<![CDATA[".into()),
        ResultNode::ProcessingInstruction {
            target: "hint".into(),
            value: "<![CDATA[".into(),
        },
    ] {
        let misleading = SemanticResult {
            children: vec![marker, ResultNode::Text("é".into())],
        };
        let error = serialize_xml_bytes(
            &misleading,
            &ordinary,
            "marker",
            4096,
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert_eq!(error.code, "FXSR1009");
    }
    ordinary.method = Some("text".into());
    for text in ["<![CDATA[é]]>", "<![CDATA[ascii]]>"] {
        let literal = SemanticResult {
            children: vec![ResultNode::Text(text.into())],
        };
        let bytes = serialize_xml_bytes(
            &literal,
            &ordinary,
            "literal",
            4096,
            &mut InvocationControl::unbounded(),
        );
        if text.is_ascii() {
            assert_eq!(bytes.unwrap(), text.as_bytes());
        } else {
            assert_eq!(bytes.unwrap_err().code, "FXSR1009");
        }
    }
}

#[test]
fn byte_serialization_emits_and_accounts_for_a_utf8_byte_order_mark() {
    let result = SemanticResult {
        children: vec![ResultNode::Text("result".to_owned())],
    };
    let settings = crate::xslt::golden_semantics_experiment::OutputSettings {
        method: Some("text".to_owned()),
        version: None,
        html_version: None,
        encoding: Some("UTF-8".to_owned()),
        media_type: None,
        doctype_system: None,
        doctype_public: None,
        include_content_type: None,
        escape_uri_attributes: None,
        byte_order_mark: Some(true),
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
        "utf8-bom-bytes",
        9,
        &mut InvocationControl::unbounded(),
    )
    .expect("the byte lane should prepend the UTF-8 byte-order mark");
    assert_eq!(bytes, b"\xef\xbb\xbfresult");

    let failure = serialize_xml_bytes(
        &result,
        &settings,
        "utf8-bom-limit",
        8,
        &mut InvocationControl::unbounded(),
    )
    .expect_err("the byte limit must include the byte-order mark");
    assert_eq!(failure.code, "FXSR0002");
    assert_eq!(failure.category, FailureCategory::Limit);
}
