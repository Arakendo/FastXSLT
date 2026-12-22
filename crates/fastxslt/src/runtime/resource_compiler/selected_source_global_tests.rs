use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

const SHEET: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output method="text"/>
<xsl:variable name="tree" xml:space="preserve"><a> <!--gap--><b><xsl:value-of select="r/item"/></b> </a></xsl:variable>
<xsl:template match="/"><out><xsl:value-of select="$tree"/></out></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn source_global_space_first_value_and_control_isolation() {
    for (space, pad) in [("preserve", " "), ("default", "")] {
        let xml = SHEET.replace("preserve", space);
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        assert_eq!(program.processor, ProcessorPolicyStamp::Xslt10Reference);
        assert_eq!(
            program.preprocessing,
            StylesheetPreprocessingStamp::StrictXslt10Reference
        );
        for (input, expected) in [
            ("<r><item>first</item><item>second</item></r>", "first"),
            ("<r/>", ""),
            ("<r><item>new</item></r>", "new"),
        ] {
            check_tree(&program, input, &format!("{pad}{expected}{pad}"));
        }
    }
}

#[test]
fn source_global_stays_standalone_and_string_only() {
    for xml in [
        SHEET.replace("1.0", "2.0"),
        SHEET.replace("xsl:variable", "xsl:param"),
        SHEET.replace("r/item", "r/item[1]"),
        SHEET.replace("r/item", "$tree"),
        SHEET.replace("r/item", "a/b/c/d/e/f/g/h/i"),
        SHEET.replace("<a>", "<a xsl:version='2.0'>"),
        SHEET.replace("<b>", "<b a='{.}'>"),
        SHEET.replace("$tree", "string($tree)"),
        SHEET.replace("<out>", "<out><xsl:variable name='tree' select='1'/>"),
        SHEET.replace("<xsl:template", "<xsl:param name='extra'/><xsl:template"),
        SHEET.replace("</b>", "<xsl:value-of select='r/other'/></b>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{xml}"
        );
    }
    for edge in ["include", "import"] {
        let xml = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:{edge} href="part.xsl"/></xsl:stylesheet>"#
        );
        assert_eq!(
            selected(&[
                (PRINCIPAL, &xml),
                ("https://example.invalid/part.xsl", SHEET)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}

fn check_tree(program: &StylesheetProgram, input: &str, expected: &str) {
    check_tree_read(program, input, expected, WorkDomain::XdmStringValueNode);
}

fn check_tree_read(
    program: &StylesheetProgram,
    input: &str,
    expected: &str,
    read_domain: WorkDomain,
) {
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            input.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();

    let run = |c: &mut InvocationControl| execute(program, &source, "source-tree", c);
    let mut measured = InvocationControl::unbounded();
    assert_eq!(run(&mut measured).unwrap(), expected);
    for domain in [WorkDomain::XdmNode, read_domain, WorkDomain::XPathNodeVisit] {
        let used = measured.consumed(domain);
        assert!(used > 0);
        for limit in [used - 1, used] {
            let mut limits = WorkLimits::unbounded();
            match domain {
                WorkDomain::XdmNode => limits.xdm_nodes = limit,
                WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = limit,
                WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                WorkDomain::XPathOperation => limits.xpath_operations = limit,
                _ => unreachable!(),
            }
            let result = run(&mut InvocationControl::new(
                CancellationToken::new(),
                limits,
            ));
            if limit == used {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        assert!(
            run(&mut InvocationControl::unbounded().cancelling_on_charge(domain, used - 1))
                .unwrap_err()
                .contains("FXCT0001")
        );
    }
    assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), expected);
}

const GLOBAL_STRING: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output method="text"/>
<xsl:variable name="tree"><xsl:value-of select="r/item"/></xsl:variable>
<xsl:template match="r"><out><xsl:value-of select="string($tree)"/></out></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn global_tree_string_uses_root_focus_and_first_node() {
    for profile in [false, true] {
        let program = compiler_program(GLOBAL_STRING, profile);
        check_tree(
            &program,
            "<r><item>α<n>β</n>γ</item><item>skip</item></r>",
            "αβγ",
        );
        check_tree(&program, "<r/>", "");
        check_tree(&program, "<r><item>new</item></r>", "new");
        check_tree(
            &compiler_program(&GLOBAL_STRING.replace("r/item", "r"), profile),
            "<r>one<a>two</a></r>",
            "onetwo",
        );
    }
}

#[test]
fn global_tree_string_keeps_other_consumers_guarded() {
    for bad in [
        GLOBAL_STRING.replace("r/item", "r/item/sub"),
        GLOBAL_STRING.replace("string($tree)", "number($tree)"),
        GLOBAL_STRING.replace("string($tree)", "boolean($tree)"),
        GLOBAL_STRING.replace("string($tree)", "$tree"),
        GLOBAL_STRING.replace("string($tree)", "string($other)"),
        GLOBAL_STRING.replace("<out>", r#"<out a="{$tree}">"#),
        GLOBAL_STRING.replace("<out>", r#"<out><xsl:value-of select="$tree"/>"#),
        GLOBAL_STRING.replace(
            "<out>",
            r#"<xsl:variable name="tree" select="'other'"/><out>"#,
        ),
        GLOBAL_STRING.replace("xsl:variable", "xsl:param"),
        GLOBAL_STRING.replace(
            "<xsl:template",
            r#"<xsl:template match="other"/><xsl:template"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
    for edge in ["include", "import"] {
        let root = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:{edge} href="part.xsl"/></xsl:stylesheet>"#
        );
        assert_eq!(
            selected(&[
                (PRINCIPAL, &root),
                ("https://example.invalid/part.xsl", GLOBAL_STRING)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn global_tree_number_converts_document_root_string_value() {
    let sheet = GLOBAL_STRING
        .replace("r/item", "r")
        .replace("string($tree)", "number($tree)");
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        check_tree(&program, "<r> -1<n>2</n>.50 </r>", "-12.5");
        check_tree(&program, "<r>invalid</r>", "NaN");
        check_tree(&program, "<r/>", "NaN");
        check_tree(&program, "<r>0</r>", "0");
        check_tree(
            &compiler_program(&sheet.replace("select=\"r\"", "select=\"item\""), profile),
            "<r><item>7</item></r>",
            "NaN",
        );
    }
}

#[test]
fn global_tree_boolean_observes_the_root_even_when_no_text_was_constructed() {
    let sheet = GLOBAL_STRING
        .replace("r/item", "r")
        .replace("string($tree)", "boolean($tree)");
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        for input in ["<r>text</r>", "<r>0</r>", "<r>false</r>", "<r/>"] {
            check_tree_read(&program, input, "true", WorkDomain::XPathOperation);
        }
        let absent = sheet.replace("select=\"r\"", "select=\"missing\"");
        check_tree_read(
            &compiler_program(&absent, profile),
            "<r/>",
            "true",
            WorkDomain::XPathOperation,
        );
    }
    for bad in [
        sheet.replace("boolean($tree)", "boolean($other)"),
        sheet.replace("boolean($tree)", "not($tree)"),
        sheet.replace("<out>", r#"<out><xsl:value-of select="string($tree)"/>"#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

const TEXT_GLOBAL: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/>
    <xsl:variable name="v"> 01é </xsl:variable>
    <xsl:template match="/">[<xsl:value-of select="$v"/>|<xsl:value-of select="$v"/>]</xsl:template>
</xsl:stylesheet>"#;

#[test]
fn global_text_is_built_once_and_visited_per_direct_read() {
    let source = Document::from_parsed(
        parse_document("urn:example", b"<doc/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let expected = "[ 01é | 01é ]";
    for selected_profile in [false, true] {
        let program = compiler_program(TEXT_GLOBAL, selected_profile);
        let run = |c: &mut InvocationControl| execute(&program, &source, "global-text", c);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(run(&mut measured).unwrap(), expected);
        for (domain, used) in [
            (WorkDomain::XdmNode, 1),
            (WorkDomain::XdmStringValueNode, 2),
            (WorkDomain::ResultTextByte, expected.len()),
            (WorkDomain::SerializedByte, expected.len()),
        ] {
            assert_eq!(measured.consumed(domain), used, "{domain:?}");
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::XdmNode => limits.xdm_nodes = limit,
                    WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = limit,
                    WorkDomain::ResultTextByte => limits.result_text_bytes = limit,
                    WorkDomain::SerializedByte => limits.serialized_bytes = limit,
                    _ => unreachable!(),
                }
                let output = run(&mut InvocationControl::new(
                    CancellationToken::new(),
                    limits,
                ));
                if limit == used {
                    assert_eq!(output.unwrap(), expected);
                } else {
                    assert!(output.unwrap_err().contains("FXCT0002"));
                }
            }
            // Cancellation counts calls, whereas byte limits count UTF-8 bytes.
            let accepted = usize::from(domain == WorkDomain::XdmStringValueNode);
            let mut cancel = InvocationControl::unbounded().cancelling_on_charge(domain, accepted);
            assert!(run(&mut cancel).unwrap_err().contains("FXCT0001"));
        }
        assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), expected);
    }
}

#[test]
fn direct_text_global_excludes_other_readers_and_composition() {
    for other in [
        TEXT_GLOBAL.replace("1.0", "2.0"),
        TEXT_GLOBAL.replace("$v", "string($v)"),
        TEXT_GLOBAL.replace("$v", "$V"),
        TEXT_GLOBAL.replace(" 01é ", "<xsl:text>text</xsl:text>"),
        TEXT_GLOBAL.replace("<xsl:variable ", "<xsl:variable xml:space='preserve' "),
        TEXT_GLOBAL.replace("<xsl:template", "<xsl:param name='p'/><xsl:template"),
        TEXT_GLOBAL.replace('[', "<xsl:variable name='v' select='1'/>["),
        TEXT_GLOBAL.replace('[', "<out>").replace(']', "</out>"),
        TEXT_GLOBAL.replace(
            "</xsl:stylesheet>",
            "<xsl:template match='a'/></xsl:stylesheet>",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
    for edge in ["include", "import"] {
        let root = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:{edge} href="part.xsl"/></xsl:stylesheet>"#
        );
        assert_eq!(
            selected(&[
                (PRINCIPAL, &root),
                ("https://example.invalid/part.xsl", TEXT_GLOBAL)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn supplied_string_skips_global_text_default_for_this_invocation_only() {
    use crate::runtime::golden_runtime_experiment::runtime_context::InvocationParameter;
    use crate::runtime::golden_runtime_experiment::{
        MultipleMatchPolicy, execute_program_with_parameters, serialize_xml,
    };
    use crate::xdm::atomic_value_experiment::AtomicValue;
    use std::collections::BTreeMap;

    let source = Document::from_parsed(
        parse_document("urn:example", b"<doc/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let flat = TEXT_GLOBAL.replace("xsl:variable", "xsl:param");
    let wrapped = flat.replace('[', "<root>[").replace(']', "]</root>");
    let alias = qualified_text_sheet(&flat);
    for (sheet, key) in [(&flat, "v"), (&wrapped, "v"), (&alias, "Q{urn:globals}v")] {
        for selected_profile in [false, true] {
            let program = compiler_program(sheet, selected_profile);
            let run = |value: Option<&str>, control: &mut InvocationControl| {
                let mut params = BTreeMap::new();
                if let Some(value) = value {
                    params.insert(
                        key.to_owned(),
                        InvocationParameter {
                            value: AtomicValue::string(value).into(),
                            tunnel: false,
                        },
                    );
                }
                let result = execute_program_with_parameters(
                    &program,
                    &source,
                    &params,
                    MultipleMatchPolicy::UseLast,
                    "param-text",
                    control,
                )?;
                serialize_xml(&result, &program.output, "param-text", 1024, control)
            };
            let limited = |nodes, visits| {
                InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_nodes: nodes,
                        xdm_string_value_nodes: visits,
                        ..WorkLimits::unbounded()
                    },
                )
            };
            let expected = "[ 01é | 01é ]";
            assert_eq!(run(None, &mut limited(1, 2)).unwrap(), expected);
            for (nodes, visits) in [(0, 2), (1, 1)] {
                assert_eq!(
                    run(None, &mut limited(nodes, visits)).unwrap_err().code,
                    "FXCT0002"
                );
            }
            for domain in [WorkDomain::XdmNode, WorkDomain::XdmStringValueNode] {
                let mut cancel = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
                assert_eq!(run(None, &mut cancel).unwrap_err().code, "FXCT0001");
            }
            for value in ["host", ""] {
                assert_eq!(
                    run(Some(value), &mut limited(0, 0)).unwrap(),
                    format!("[{value}|{value}]")
                );
            }
            assert_eq!(run(None, &mut limited(1, 2)).unwrap(), expected);
        }
    }
    for other in [
        wrapped.replace("<root>", "<root id='a'>"),
        wrapped
            .replace("<root>", "<root><sub>")
            .replace("</root>", "</sub></root>"),
        wrapped.replace("$v", "number($v)"),
        wrapped.replace("<root>", "<xsl:variable name='v' select='2'/><root>"),
        wrapped.replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

fn qualified_text_sheet(sheet: &str) -> String {
    sheet
        .replace(r#"name="v""#, r#"xmlns:d="urn:globals" name="d:v""#)
        .replace(r#"select="$v""#, r#"xmlns:r="urn:globals" select="$r:v""#)
}

#[test]
fn qualified_global_text_resolves_each_direct_read_in_its_own_scope() {
    let source = Document::from_parsed(
        parse_document("urn:example", b"<doc/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let alias = qualified_text_sheet(TEXT_GLOBAL);
    let same = alias.replace("xmlns:r", "xmlns:d").replace("$r:v", "$d:v");
    for sheet in [&same, &alias] {
        for profile in [false, true] {
            let program = compiler_program(sheet, profile);
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&program, &source, "alias", &mut measured).unwrap(),
                "[ 01é | 01é ]"
            );
            assert_eq!(measured.consumed(WorkDomain::XdmNode), 1);
            assert_eq!(measured.consumed(WorkDomain::XdmStringValueNode), 2);
        }
    }
    for other in [
        same.replacen("urn:globals", "urn:other", 1),
        alias.replacen(r#"xmlns:r="urn:globals""#, r#"xmlns:r="urn:other""#, 1),
        alias.replacen("$r:v", "$r:other", 1),
        alias.replace("$r:v", "$v"),
        alias.replace("$r:v", "$missing:v"),
        alias.replace("$r:v", "string($r:v)"),
        alias.replace('[', "<root>[").replace(']', "]</root>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

const FORWARD: &str = r#"<xsl:variable name="first" select="$later"/>"#;
const INTEGER: &str = r#"<xsl:variable name="later" select="0007"/>"#;
const READ_ALIAS: &str = r#"[<xsl:value-of select="$first"/>]"#;

#[test]
fn forward_global_variable_reads_the_later_integer() {
    let input = Document::from_parsed(
        parse_document("urn:source", b"<r/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for (value, expected) in [("0007", "[7]"), ("999999999999999", "[999999999999999]")] {
        let sheet = global_alias_sheet(
            &format!("{FORWARD}{INTEGER}").replace("0007", value),
            READ_ALIAS,
        );
        for profile in [false, true] {
            let program = compiler_program(&sheet, profile);
            let run = |c: &mut InvocationControl| execute(&program, &input, "variable", c);
            let limited = |result_text_bytes| {
                InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        result_text_bytes,
                        ..WorkLimits::unbounded()
                    },
                )
            };
            assert!(
                run(&mut limited(expected.len() - 1))
                    .unwrap_err()
                    .contains("FXCT0002")
            );
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 1);
            assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
            assert_eq!(run(&mut limited(expected.len())).unwrap(), expected);
        }
    }
}

#[test]
fn forward_variable_rejects_other_bindings_and_consumers() {
    let sheet = global_alias_sheet(&format!("{FORWARD}{INTEGER}"), READ_ALIAS);
    for other in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("0007", "0"),
        sheet.replace("0007", "'string'"),
        sheet.replace("0007", "1234567890123456"),
        sheet.replace("0007", "$first"),
        sheet.replace("$later", "$first"),
        sheet.replace("$later", "$absent"),
        sheet.replace("$first", "$later"),
        sheet.replace("$first", "string($first)"),
        sheet.replace(
            "<xsl:template",
            "<xsl:variable name='other' select='1'/><xsl:template",
        ),
        sheet.replace('[', "<xsl:variable name='first' select='1'/>["),
        global_alias_sheet(&format!("{INTEGER}{FORWARD}"), READ_ALIAS),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
    for edge in ["include", "import"] {
        let root = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:{edge} href="part.xsl"/></xsl:stylesheet>"#
        );
        assert_eq!(
            selected(&[
                (PRINCIPAL, &root),
                ("https://example.invalid/part.xsl", &sheet)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn forward_parameter_override_precedence_and_reuse() {
    use crate::runtime::golden_runtime_experiment::{
        MultipleMatchPolicy, execute_program_with_parameters, runtime_context::InvocationParameter,
        serialize_xml,
    };
    use crate::xdm::atomic_value_experiment::AtomicValue;
    use std::collections::BTreeMap;

    let input = Document::from_parsed(
        parse_document("urn:source", b"<r/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let sheet = global_alias_sheet(
        &format!("{FORWARD}{INTEGER}").replace("xsl:variable", "xsl:param"),
        READ_ALIAS,
    );
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        for (first, later, expected) in [
            (None, None, "[7]"),
            (None, Some("0001"), "[0001]"),
            (Some("caller"), None, "[caller]"),
            (Some("é"), Some("other"), "[é]"),
            (Some(""), Some("other"), "[]"),
            (None, Some(""), "[]"),
            (None, None, "[7]"),
        ] {
            let parameters: BTreeMap<_, _> = [("first", first), ("later", later)]
                .into_iter()
                .filter_map(|(key, value)| {
                    value.map(|text| {
                        (
                            key.to_owned(),
                            InvocationParameter {
                                value: AtomicValue::string(text).into(),
                                tunnel: false,
                            },
                        )
                    })
                })
                .collect();
            let run = |control: &mut InvocationControl| {
                let result = execute_program_with_parameters(
                    &program,
                    &input,
                    &parameters,
                    MultipleMatchPolicy::UseLast,
                    "forward-param",
                    control,
                )?;
                serialize_xml(&result, &program.output, "forward-param", 1024, control)
            };
            let limited = |serialized_bytes| {
                InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        serialized_bytes,
                        ..WorkLimits::unbounded()
                    },
                )
            };
            assert_eq!(
                run(&mut limited(expected.len() - 1)).unwrap_err().code,
                "FXCT0002"
            );
            let mut cancel =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XsltInstruction, 1);
            assert_eq!(run(&mut cancel).unwrap_err().code, "FXCT0001");
            assert_eq!(run(&mut limited(expected.len())).unwrap(), expected);
        }
    }
    for other in [
        sheet.replace("0007", "$first"),
        sheet.replace("0007", "'string'"),
        sheet.replace("$first", "string($first)"),
        sheet.replace("1.0", "2.0"),
        sheet.replace("$later", "$missing"),
        sheet.replace(
            "<xsl:template",
            "<xsl:param name='other' select='2'/><xsl:template",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

fn iteration_sheet(read: &str) -> String {
    global_alias_sheet(
        "<xsl:variable name='titles' select='r/group/title'/>",
        &format!("<xsl:for-each select='$titles'>[<xsl:value-of select='{read}'/>]</xsl:for-each>"),
    )
}

fn check_iteration(sheet: &str, input: &str, expected: &str) {
    check_loop_controls(
        sheet,
        input,
        expected,
        [
            ("<r><r><group><title>decoy</title></group></r></r>", ""),
            ("<r><group><title>new</title></group></r>", "[new]"),
        ],
        false,
    );
}

fn check_loop_controls(
    sheet: &str,
    input: &str,
    expected: &str,
    reuse: [(&str, &str); 2],
    trees: bool,
) {
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        let source = |xml: &str| {
            Document::from_parsed(
                parse_document(
                    "urn:iteration",
                    xml.as_bytes(),
                    super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap()
        };
        let doc = source(input);
        let run = |control: &mut InvocationControl| execute(&program, &doc, "iteration", control);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(run(&mut measured).unwrap(), expected);
        for domain in [
            WorkDomain::XPathNodeVisit,
            WorkDomain::XdmStringValueNode,
            WorkDomain::XsltInstruction,
            WorkDomain::ResultTextByte,
            WorkDomain::SerializedByte,
        ]
        .into_iter()
        .chain(trees.then_some(WorkDomain::XdmNode))
        {
            let used = measured.consumed(domain);
            assert!(used > 0, "{domain:?}");
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::XdmNode => limits.xdm_nodes = limit,
                    WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                    WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = limit,
                    WorkDomain::XsltInstruction => limits.xslt_instructions = limit,
                    WorkDomain::ResultTextByte => limits.result_text_bytes = limit,
                    WorkDomain::SerializedByte => limits.serialized_bytes = limit,
                    _ => unreachable!(),
                }
                let result = run(&mut InvocationControl::new(
                    CancellationToken::new(),
                    limits,
                ));
                if limit == used {
                    assert_eq!(result.unwrap(), expected);
                } else {
                    assert!(result.unwrap_err().contains("FXCT0002"));
                }
            }
            let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
            assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
        }
        for (xml, text) in reuse.into_iter().chain([(input, expected)]) {
            assert_eq!(
                execute(
                    &program,
                    &source(xml),
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                text
            );
        }
    }
}

#[test]
fn global_iteration_preserves_principal_focus_and_document_order() {
    let sheet = iteration_sheet(".");
    check_iteration(
        &sheet,
        "<r><group><title>A<b>β</b><!--skip-->C</title><title/></group><group><title>D</title><title>D</title></group></r>",
        "[AβC][][D][D]",
    );
    for other in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("xsl:variable", "xsl:param"),
        sheet.replace("r/group/title", "r/group/title[1]"),
        sheet.replace("r/group/title", "r/group/q:title"),
        sheet.replace("r/group/title", "/r/group/title"),
        sheet.replace("titles", "q:titles"),
        sheet.replace("select='.'", "select='@id'"),
        sheet.replace("[<xsl:", "<xsl:sort/>[<xsl:"),
        sheet.replace(
            "<xsl:for-each",
            "<xsl:variable name='titles' select='1'/><xsl:for-each",
        ),
        sheet.replace("]</xsl:", "<xsl:value-of select='.'/>]</xsl:"),
        sheet.replace(
            "</xsl:stylesheet>",
            "<xsl:template match='a'/></xsl:stylesheet>",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn global_iteration_converts_only_the_first_child_but_charges_all_visits() {
    let sheet = iteration_sheet("node()");
    check_iteration(
        &sheet,
        "<r><group><title><!--first-->later</title><title><?mark data?>later</title><title> <b/></title><title a='skip'/><title><b>A<i>β</i><!--skip--></b>later</title><title>T<b/>later</title></group></r>",
        "[first][data][ ][][Aβ][T]",
    );
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        let costs = |count| {
            let ignored = "<skip><nested>later</nested></skip>".repeat(count);
            let xml = format!("<r><group><title><b>first</b>{ignored}</title></group></r>");
            let doc = Document::from_parsed(
                parse_document("urn:wide", xml.as_bytes(), super::super::super::XML_LIMITS)
                    .unwrap(),
            )
            .unwrap();
            let mut control = InvocationControl::unbounded();
            assert_eq!(
                execute(&program, &doc, "wide", &mut control).unwrap(),
                "[first]"
            );
            (
                control.consumed(WorkDomain::XPathNodeVisit),
                control.consumed(WorkDomain::XdmStringValueNode),
            )
        };
        let (visits, reads) = costs(0);
        let (wide_visits, wide_reads) = costs(64);
        assert!(wide_visits >= visits + 64);
        assert_eq!(wide_reads, reads);
    }
    for read in ["node()[2]", "child::node()", "text()", "node()/node()"] {
        assert_eq!(
            selected(&[(PRINCIPAL, &iteration_sheet(read))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{read}"
        );
    }
}

#[test]
fn qualified_global_iteration_uses_expanded_names_at_each_site() {
    let sheet = global_alias_sheet(
        "<xsl:variable name='q:x' select='r/other/title'/><xsl:variable xmlns:b='urn:b' name='b:x' select='r/group/title'/>",
        "<xsl:for-each xmlns:q='urn:b' select='$q:x'>[<xsl:value-of select='node()'/>]</xsl:for-each>",
    );
    let xml = "<r><other><title>other</title></other><group><title><b>first</b>ignored</title><title>second</title></group></r>";
    check_iteration(&sheet, xml, "[first][second]");
    let three = sheet.replace(
        "<xsl:template",
        "<xsl:variable name='q:y' select='r/unused/title'/><xsl:template",
    );
    check_iteration(&three, xml, "[first][second]");
    for profile in [false, true] {
        let program = compiler_program(&sheet.replace("xmlns:q='urn:b' ", ""), profile);
        let doc = Document::from_parsed(
            parse_document("urn:other", xml.as_bytes(), super::super::super::XML_LIMITS).unwrap(),
        )
        .unwrap();
        assert_eq!(
            execute(&program, &doc, "other", &mut InvocationControl::unbounded()).unwrap(),
            "[other]"
        );
    }
    let duplicate = sheet.replace("urn:b", "urn:q");
    assert_eq!(
        selected(&[(PRINCIPAL, &duplicate)]).unwrap_err().code,
        "FXST0022"
    );
    for other in [
        sheet.replace("$q:x", "$q:missing"),
        sheet.replace("$q:x", "$absent:x"),
        sheet.replace("name='q:x'", "name='x'"),
        sheet.replace("r/other/title", "r/other/title[1]"),
        sheet.replace("node()", "."),
        sheet.replace("xsl:variable", "xsl:param"),
        three.replace(
            "<xsl:template",
            "<xsl:variable name='q:z' select='r/unused/title'/><xsl:template",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn text_shadow_stays_in_its_own_matched_rule() {
    let body = "<xsl:for-each select='v'>[<xsl:value-of select='$label'/>:<xsl:value-of select='text()'/>]</xsl:for-each>";
    let sheet = format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:variable name="label">global</xsl:variable>
        <xsl:template match="text()"/>
        <xsl:template match="a"><xsl:variable name="label">α</xsl:variable>{body}</xsl:template>
        <xsl:template match="b">{body}</xsl:template>
    </xsl:stylesheet>"#
    );
    let both = sheet.replace(
        "match=\"b\">",
        "match=\"b\"><xsl:variable name='label'>β</xsl:variable>",
    );
    for (xml, b) in [(&sheet, "global"), (&both, "β")] {
        check_loop_controls(
            xml,
            "<r>skip<b><v>1</v></b><a><v>2<i/>later</v><v/></a><b><v>3</v></b></r>",
            &format!("[{b}:1][α:2][α:][{b}:3]"),
            [
                ("<r><a/></r>", ""),
                ("<r><b><v>4</v></b></r>", &format!("[{b}:4]")),
            ],
            true,
        );
    }
    for other in [
        sheet.replace("α", "<xsl:text>local</xsl:text>"),
        sheet.replace("xsl:variable", "xsl:param"),
        sheet.replace("$label", "string($label)"),
        sheet.replace("select='text()'", "select='.'"),
        sheet.replace("select='v'", "select='v[1]'"),
        sheet.replace("[<xsl:", "<xsl:sort/>[<xsl:"),
        sheet.replace(
            "</xsl:stylesheet>",
            "<xsl:template match='extra'/></xsl:stylesheet>",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn local_text_prefix_and_child_attribute_keep_first_node_semantics() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="photo"><xsl:variable name="dir">水</xsl:variable><out a="{$dir}/{file}" b="{size/@w}"/></xsl:template>
    </xsl:stylesheet>"#;
    check_loop_controls(
        sheet,
        "<photo><file>A<i>β</i>&amp;</file><file>later</file><size w='2'/><size w='3'/></photo>",
        r#"<out a="水/Aβ&amp;" b="2"></out>"#,
        [
            ("<photo/>", r#"<out a="水/" b=""></out>"#),
            (
                "<photo><size/><size w='7'/></photo>",
                r#"<out a="水/" b="7"></out>"#,
            ),
        ],
        true,
    );
    for other in [
        sheet.replace("xsl:variable", "xsl:param"),
        sheet.replace("$dir", "$other"),
        sheet.replace("}/{", "}-{"),
        sheet.replace("{file}", "{file[1]}"),
        sheet.replace("size/@w", "size/sub/@w"),
        sheet.replace("水", "<xsl:text>prefix</xsl:text>"),
        sheet.replace("<out ", "<out extra='1' "),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn text_global_precedes_child_dispatch_regardless_of_declaration_order() {
    let binding = "<xsl:variable name='label'>Ω</xsl:variable>";
    let rules = r#"<xsl:template match="/"><xsl:value-of select="$label"/><xsl:apply-templates select="r/item"/></xsl:template>
        <xsl:template match="item">[<xsl:value-of select="v"/>:<xsl:value-of select="w"/>]</xsl:template>
        <xsl:template match="extra"/><xsl:template match="q:*"/>"#;
    let sheet = |body: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:q="urn:q"><xsl:output method="text"/>{body}</xsl:stylesheet>"#
        )
    };
    let trailing = sheet(&format!("{rules}{binding}"));
    for xml in [&trailing, &sheet(&format!("{binding}{rules}"))] {
        check_loop_controls(
            xml,
            "<r xmlns:q='urn:q'><item><v>A<b>β</b></v><v>skip</v></item><q:item/><item><w>B</w></item></r>",
            "Ω[Aβ:][:B]",
            [("<r/>", "Ω"), ("<r><item/></r>", "Ω[:]")],
            true,
        );
    }
    for other in [
        trailing.replace("xsl:variable", "xsl:param"),
        trailing.replace("$label", "string($label)"),
        trailing.replace("r/item", "r/item[1]"),
        trailing.replace("select=\"v\"", "select=\"$label\""),
        trailing.replace("[<xsl:", "<xsl:apply-templates/>[<xsl:"),
        trailing.replace("match=\"q:*\"/>", "match=\"q:*\">text</xsl:template>"),
        trailing.replace("select=\"r/item\"", "mode='m' select=\"r/item\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn global_text_prefix_and_child_attribute_keep_binding_and_budget() {
    let binding = "<xsl:variable name='dir'>水</xsl:variable>";
    let rule = r#"<xsl:template match="pic"><out a="{$dir}/{file}" b="{size/@w}"/></xsl:template>"#;
    let sheet = |body: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/>{body}</xsl:stylesheet>"#
        )
    };
    let first = sheet(&format!("{binding}{rule}"));
    for xml in [&first, &sheet(&format!("{rule}{binding}"))] {
        check_loop_controls(
            xml,
            "<pic><file>A<i>β</i>&amp;</file><file>skip</file><size w='2'/></pic>",
            r#"<out a="水/Aβ&amp;" b="2"></out>"#,
            [
                ("<pic/>", r#"<out a="水/" b=""></out>"#),
                (
                    "<pic><size/><size w='7'/></pic>",
                    r#"<out a="水/" b="7"></out>"#,
                ),
            ],
            true,
        );
    }
    for other in [
        first.replace("xsl:variable", "xsl:param"),
        first.replace(binding, "<xsl:variable name='dir' select='r/dir'/>"),
        first.replace(binding, r#"<xsl:variable name='dir' select="'string'"/>"#),
        first.replace("$dir", "$other"),
        first.replace("<out ", &format!("{binding}<out ")),
        first.replace("}/{", "}-{"),
        first.replace("size/@w", "size/sub/@w"),
        first.replace(
            "</xsl:stylesheet>",
            "<xsl:template match='extra'/></xsl:stylesheet>",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn local_iteration_tree_joins_selected_values_without_copy_permission() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="group"><out>
            <xsl:variable name="joined"><xsl:for-each select="v"><xsl:value-of select="."/></xsl:for-each></xsl:variable>
            <xsl:text>values:</xsl:text><xsl:value-of select="$joined"/>
        </out></xsl:template>
    </xsl:stylesheet>"#;
    check_loop_controls(
        sheet,
        "<group><v>A<b>β</b><!--skip--><?pi skip?></v><v/><skip/><v>水</v><v>水</v></group>",
        "<out>values:Aβ水水</out>",
        [
            ("<group/>", "<out>values:</out>"),
            ("<group><v>&amp;</v></group>", "<out>values:&amp;</out>"),
        ],
        true,
    );
    for (old, new) in [
        ("select=\"v\"", "select=\"v[1]\""),
        ("select=\".\"", "select=\"name()\""),
        (
            "<xsl:value-of select=\".\"",
            "<xsl:sort/><xsl:value-of select=\".\"",
        ),
        (
            "<xsl:value-of select=\"$joined\"",
            "<xsl:copy-of select=\"$joined\"",
        ),
        ("$joined", "string($joined)"),
        ("</out>", "<xsl:value-of select='$joined'/></out>"),
        ("<out>", "<out a='1'>"),
        (
            "<xsl:template",
            "<xsl:variable name='another' select='1'/><xsl:template",
        ),
    ] {
        let other = sheet.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn filtered_global_iteration_keeps_source_order_and_first_named_value() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="items" select="/r/item[@k='yes']"/>
        <xsl:template match="/r"><out><xsl:for-each select="$items">
            <xsl:value-of select="v"/><xsl:text>;</xsl:text>
        </xsl:for-each></out></xsl:template>
    </xsl:stylesheet>"#;
    check_loop_controls(
        sheet,
        "<r><item k='yes'><v>A<b>β</b></v><v>skip</v></item><item k='no'><v>skip</v></item><item><v>skip</v></item><item k='yes'/><item k='yes'><v>Aβ</v></item></r>",
        "<out>Aβ;;Aβ;</out>",
        [
            ("<r/>", "<out></out>"),
            ("<r><item k='yes'><v>new</v></item></r>", "<out>new;</out>"),
        ],
        false,
    );
    for (old, new) in [
        ("xsl:variable", "xsl:param"),
        ("@k='yes'", "@k!='yes'"),
        ("@k='yes'", "@k=$other"),
        ("@k='yes'", "1"),
        ("$items", "$missing"),
        ("<xsl:value-of", "<xsl:sort/><xsl:value-of"),
        ("select=\"v\"", "select=\".\""),
        ("</out>", "<xsl:value-of select='$items'/></out>"),
        ("match=\"/r\"", "match=\"/other\""),
    ] {
        let other = sheet.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}
