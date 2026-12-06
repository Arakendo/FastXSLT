//! Differential output, charge-point and namespace-unwind controls.

#[cfg(feature = "allocation-observation")]
mod cdata_allocation;

use super::super::{NamespaceMode, NormalizationForm};
use super::*;
use crate::execution_control_experiment::{InvocationControl, WorkDomain, WorkLimits};
use crate::xml::quick_xml_experiment::{ExpandedName, NamespaceBinding};

fn name(namespace: Option<&str>, local: &str) -> ExpandedName {
    ExpandedName {
        namespace: namespace.map(str::to_owned),
        local: local.to_owned(),
    }
}

fn element(namespace: Option<&str>, local: &str, children: Vec<ResultNode>) -> ResultNode {
    ResultNode::Element {
        name: name(namespace, local),
        namespaces: Vec::new().into(),
        attributes: Vec::new(),
        children,
    }
}

fn fixture(namespace: Option<&str>) -> ResultNode {
    let mut root = element(
        namespace,
        "html",
        vec![
            element(namespace, "head", vec![element(namespace, "meta", vec![])]),
            element(
                namespace,
                "body",
                vec![
                    element(namespace, "script", vec![ResultNode::Text("a<&é".into())]),
                    element(namespace, "data", vec![ResultNode::Text("x]]>y".into())]),
                    element(namespace, "br", vec![]),
                    ResultNode::Comment("comment".into()),
                    ResultNode::ProcessingInstruction {
                        target: "pi".into(),
                        value: "value".into(),
                    },
                    ResultNode::Xslt10DisableOutputEscapingText("<raw/>".into()),
                ],
            ),
        ],
    );
    if let ResultNode::Element {
        namespaces,
        attributes,
        children,
        ..
    } = &mut root
    {
        *namespaces = vec![
            NamespaceBinding {
                prefix: None,
                namespace: namespace.unwrap_or("").into(),
            },
            NamespaceBinding {
                prefix: Some("p".into()),
                namespace: "urn:attribute".into(),
            },
        ]
        .into();
        attributes.push(ResultAttribute {
            name: name(Some("urn:attribute"), "key"),
            value: "a&\"é".into(),
        });
        children.push(element(None, "plain", vec![]));
    }
    root
}

fn options<'a>(cdata: &'a [ExpandedName], maps: &'a [(char, String)]) -> SerializationOptions<'a> {
    SerializationOptions {
        cdata_section_elements: cdata,
        suppress_indentation_elements: &[],
        character_map: maps,
        xhtml_mode: XhtmlMode::None,
        content_type_media_type: Some("text/html"),
        content_type_encoding: "UTF-8",
        html_mode: HtmlMode::None,
        html_raw_text_context: HtmlRawTextContext::Inactive,
        escape_uri_attributes: true,
        normalization_form: NormalizationForm::Nfc,
        xml_empty_element_tag: false,
        indent: true,
        indentation_state: IndentationState::Enabled,
    }
}

fn run(
    node: &ResultNode,
    options: SerializationOptions<'_>,
    recursive: bool,
    byte_limit: usize,
    work_limit: usize,
    cancel_at: Option<usize>,
) -> (Result<(), ExecutionFailure>, String, usize) {
    let mut control = InvocationControl::new(
        crate::execution_control_experiment::CancellationToken::new(),
        WorkLimits {
            serialized_bytes: work_limit,
            ..WorkLimits::unbounded()
        },
    );
    if let Some(index) = cancel_at {
        control = control.cancelling_on_charge(WorkDomain::SerializedByte, index);
    }
    let mode = if options.xhtml_mode == XhtmlMode::DefaultNamespace {
        NamespaceMode::CompleteClone
    } else {
        NamespaceMode::ScopedStack
    };
    let mut scope = NamespaceScope::new(mode);
    let mut output = BudgetedString::new(byte_limit, "writer-parity", &mut control);
    let result = if recursive {
        recursive_reference::serialize_node(node, &mut scope, options, 0, &mut output)
    } else {
        serialize_node(node, &mut scope, options, 0, &mut output)
    };
    let bytes = output.finish();
    // The root's p binding must be gone even after a nested output failure.
    let probe = element(Some("urn:attribute"), "probe", vec![]);
    let mut fresh_control = InvocationControl::unbounded();
    let mut fresh_output = BudgetedString::new(8192, "unwind", &mut fresh_control);
    assert!(serialize_node(&probe, &mut scope, options, 0, &mut fresh_output).is_err());
    (result, bytes, control.consumed(WorkDomain::SerializedByte))
}

#[test]
fn xml_indentation_formats_nontext_comments_and_processing_instructions() {
    let cases = [
        (vec![ResultNode::Comment("one".into())], "<r><!--one--></r>"),
        (
            vec![ResultNode::ProcessingInstruction {
                target: "pi".into(),
                value: "v".into(),
            }],
            "<r><?pi v?></r>",
        ),
        (
            vec![
                element(None, "e", vec![]),
                ResultNode::Comment("one".into()),
                ResultNode::ProcessingInstruction {
                    target: "pi".into(),
                    value: "v".into(),
                },
            ],
            "<r>\n  <e></e>\n  <!--one-->\n  <?pi v?>\n</r>",
        ),
    ];
    for (children, expected) in cases {
        let node = element(None, "r", children);
        let options = options(&[], &[]);
        for recursive in [false, true] {
            let (result, actual, charged) =
                run(&node, options, recursive, usize::MAX, usize::MAX, None);
            result.unwrap();
            assert_eq!(actual, expected);
            assert_eq!(charged, expected.len());
            assert!(
                run(
                    &node,
                    options,
                    recursive,
                    expected.len(),
                    expected.len(),
                    None
                )
                .0
                .is_ok()
            );
            assert!(
                run(
                    &node,
                    options,
                    recursive,
                    expected.len() - 1,
                    usize::MAX,
                    None
                )
                .0
                .is_err()
            );
            assert!(
                run(
                    &node,
                    options,
                    recursive,
                    usize::MAX,
                    expected.len() - 1,
                    None
                )
                .0
                .is_err()
            );
            assert!(
                run(&node, options, recursive, usize::MAX, usize::MAX, Some(2))
                    .0
                    .is_err()
            );
        }
    }
}

#[test]
fn xml_comment_indentation_keeps_mixed_text_and_suppressed_content_inline() {
    let cases = [
        (
            vec![
                ResultNode::Text(" ".into()),
                ResultNode::Comment("one".into()),
            ],
            "<r> <!--one--></r>",
        ),
        (
            vec![
                ResultNode::Xslt10DisableOutputEscapingText("x".into()),
                ResultNode::Comment("one".into()),
            ],
            "<r>x<!--one--></r>",
        ),
    ];
    for (children, expected) in cases {
        let node = element(None, "r", children);
        assert_eq!(
            run(
                &node,
                options(&[], &[]),
                false,
                usize::MAX,
                usize::MAX,
                None
            )
            .1,
            expected
        );
    }
    let node = element(None, "r", vec![ResultNode::Comment("one".into())]);
    let suppress = [name(None, "r")];
    let mut options = options(&[], &[]);
    options.suppress_indentation_elements = &suppress;
    assert_eq!(
        run(&node, options, false, usize::MAX, usize::MAX, None).1,
        "<r><!--one--></r>"
    );
    options.suppress_indentation_elements = &[];
    options.indent = false;
    assert_eq!(
        run(&node, options, false, usize::MAX, usize::MAX, None).1,
        "<r><!--one--></r>"
    );
}

#[test]
fn iterative_writer_matches_recursive_output_modes_and_work_charges() {
    let maps = [('é', "mapped".into())];
    for namespace in [
        None,
        Some("urn:result"),
        Some("http://www.w3.org/1999/xhtml"),
    ] {
        let node = fixture(namespace);
        let cdata = [name(namespace, "data")];
        for html in [HtmlMode::None, HtmlMode::Legacy, HtmlMode::Five] {
            for xhtml in [
                XhtmlMode::None,
                XhtmlMode::PreservePrefixes,
                XhtmlMode::DefaultNamespace,
            ] {
                for indent in [false, true] {
                    for xml_empty_element_tag in [false, true] {
                        let options = SerializationOptions {
                            html_mode: html,
                            xhtml_mode: xhtml,
                            indent,
                            xml_empty_element_tag,
                            ..options(&cdata, &maps)
                        };
                        let expected = run(&node, options, true, 8192, usize::MAX, None);
                        assert!(expected.0.is_ok());
                        assert_eq!(run(&node, options, false, 8192, usize::MAX, None), expected);
                    }
                }
            }
        }
    }
}

#[test]
fn iterative_writer_preserves_failure_prefix_charges_and_namespace_unwind() {
    let node = fixture(Some("urn:result"));
    let options = options(&[], &[]);
    let full = run(&node, options, true, 8192, usize::MAX, None);
    for limit in 0..=full.1.len() {
        assert_eq!(
            run(&node, options, false, limit, usize::MAX, None),
            run(&node, options, true, limit, usize::MAX, None)
        );
        assert_eq!(
            run(&node, options, false, 8192, limit, None),
            run(&node, options, true, 8192, limit, None)
        );
    }
    for charge in 0..=full.1.len() {
        assert_eq!(
            run(&node, options, false, 8192, usize::MAX, Some(charge)),
            run(&node, options, true, 8192, usize::MAX, Some(charge))
        );
    }
}

#[test]
fn cdata_payload_matches_complete_buffer_reference_across_utf8_boundaries() {
    use unicode_normalization::UnicodeNormalization;

    let mut payloads = vec![
        String::new(),
        "x<>&é".to_owned(),
        "]".repeat(16385),
        "]]>]]>]]]>tail]]".repeat(1000),
        "😀日é".repeat(2000),
    ];
    for offset in 4092..=4098 {
        for boundary in ["]]>", "]]]>", "😀]]>", "日]]>", "é]]>", "e\u{301}]]>"] {
            payloads.push(format!("{}{boundary}tail", "x".repeat(offset)));
        }
    }
    for payload in payloads {
        for form in [
            NormalizationForm::None,
            NormalizationForm::Nfc,
            NormalizationForm::Nfd,
        ] {
            let normalized = match form {
                NormalizationForm::None => payload.clone(),
                NormalizationForm::Nfc => payload.nfc().collect(),
                NormalizationForm::Nfd => payload.nfd().collect(),
            };
            let expected = format!(
                "<![CDATA[{}]]>",
                normalized.replace("]]>", "]]]]><![CDATA[>")
            );
            let mut control = InvocationControl::unbounded();
            let mut output = BudgetedString::new(expected.len(), "cdata-reference", &mut control);
            serialize_cdata(&payload, form, &mut output).unwrap();
            assert_eq!(output.finish(), expected);
            assert_eq!(control.consumed(WorkDomain::SerializedByte), expected.len());
        }
    }
}

#[test]
fn cdata_byte_limits_cover_both_markers_and_delimiter_expansion() {
    let expected = "<![CDATA[é]]]]><![CDATA[>]]>";
    for cap in 0..=expected.len() {
        let mut control = InvocationControl::unbounded();
        let mut output = BudgetedString::new(cap, "cdata-cap", &mut control);
        let rendered =
            serialize_cdata("é]]>", NormalizationForm::None, &mut output).map(|()| output.finish());
        if cap == expected.len() {
            assert_eq!(rendered.unwrap(), expected);
        } else {
            assert_eq!(rendered.unwrap_err().code, "FXSR0002", "cap {cap}");
        }
    }
}

#[test]
fn cdata_xml_serialization_bounds_cancellation_and_reuse() {
    use super::super::{SemanticResult, serialize_xml};
    use crate::execution_control_experiment::CancellationToken;
    use crate::xslt::golden_semantics_experiment::OutputSettings;

    let payload = format!("{}]]>{}", "x".repeat(12000), "😀".repeat(2000));
    let result = SemanticResult {
        children: vec![element(
            None,
            "r",
            vec![
                element(None, "data", vec![ResultNode::Text(payload.clone())]),
                element(None, "other", vec![ResultNode::Text("<&".to_owned())]),
            ],
        )],
    };
    let settings = OutputSettings {
        method: Some("xml".to_owned()),
        version: None,
        html_version: None,
        encoding: Some("UTF-8".to_owned()),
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
        cdata_section_elements: vec![name(None, "data")],
        suppress_indentation_elements: Vec::new(),
        omit_xml_declaration: true,
        indent: None,
    };
    let expected = format!(
        "<r><data><![CDATA[{}]]></data><other>&lt;&amp;</other></r>",
        payload.replace("]]>", "]]]]><![CDATA[>")
    );
    let render = |cap, control: &mut InvocationControl| {
        serialize_xml(&result, &settings, "cdata-control", cap, control)
    };
    let mut exact = InvocationControl::new(
        CancellationToken::new(),
        WorkLimits {
            serialized_bytes: expected.len(),
            ..WorkLimits::unbounded()
        },
    );
    assert_eq!(render(expected.len(), &mut exact).unwrap(), expected);
    assert_eq!(exact.consumed(WorkDomain::SerializedByte), expected.len());
    for cap in [21, expected.len() - 1] {
        assert_eq!(
            render(cap, &mut InvocationControl::unbounded())
                .unwrap_err()
                .code,
            "FXSR0002"
        );
        let mut limited = InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                serialized_bytes: cap,
                ..WorkLimits::unbounded()
            },
        );
        assert_eq!(render(cap, &mut limited).unwrap_err().code, "FXCT0002");
    }

    // Locate faults by bytes successfully written, independently of the number
    // of markup charges. Both sides of the embedded terminator must be interruptible.
    let body_start = "<r><data><![CDATA[".len();
    let split_end = body_start + 12000 + "]]]]><![CDATA[>".len();
    let body_end = split_end + 8000;
    let mut before_split = false;
    let mut after_split = false;
    for charge in 0..64 {
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, charge);
        match render(expected.len(), &mut cancel) {
            Ok(bytes) => {
                assert_eq!(bytes, expected);
                break;
            }
            Err(failure) => {
                assert_eq!(failure.code, "FXCT0001");
                assert_eq!(failure.request_id.as_deref(), Some("cdata-control"));
                let written = cancel.consumed(WorkDomain::SerializedByte);
                before_split |= written > body_start && written < body_start + 12000;
                after_split |= written > split_end && written < body_end;
            }
        }
    }
    assert!(before_split && after_split);
    assert_eq!(
        render(expected.len(), &mut InvocationControl::unbounded()).unwrap(),
        expected
    );
}
