use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

fn program(
    version: &str,
    select: &str,
    strip: bool,
) -> Result<StylesheetProgram, ExecutionFailure> {
    let whitespace = if strip {
        r#"<xsl:strip-space elements="*"/>"#
    } else {
        ""
    };
    selected(&[(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{whitespace}<xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="r/group"><xsl:copy-of select="{select}"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
        ),
    )])
}

fn source() -> Document {
    Document::from_parsed(
        parse_document(
            "urn:copy-path-source",
            b"<r><top>T</top><group><!--control--><a><b n='1'>one</b><b n='2'>two</b></a></group></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn selected_copy_path_root_relative_order_and_empty_selection() {
    for version in ["1.0", "2.0", "3.0"] {
        for (select, expected) in [
            ("a/b", r#"<out><b n="1">one</b><b n="2">two</b></out>"#),
            ("/r/top", "<out><top>T</top></out>"),
            (" /r/top ", "<out><top>T</top></out>"),
            ("/r/missing", "<out></out>"),
            ("r/top", "<out></out>"),
        ] {
            let compiled = program(version, select, false).unwrap();
            for _ in 0..2 {
                assert_eq!(
                    execute(
                        &compiled,
                        &source(),
                        "copy-path",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
    }
}

#[test]
fn selected_copy_path_preserves_subtree_namespaces_and_effective_whitespace() {
    let source = Document::from_parsed(
        parse_document(
            "urn:copy-path-source",
            br#"<r><group/><a xmlns:p="urn:p" p:id="v">  <p:b>text</p:b>  </a></r>"#,
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for strip in [false, true] {
        let compiled = program("2.0", "/r/a", strip).unwrap();
        let actual = execute(
            &compiled,
            &source,
            "copy-view",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        assert!(actual.contains("xmlns:p=\"urn:p\""));
        assert!(actual.contains("p:id=\"v\""));
        assert!(actual.contains("<p:b>text</p:b>"));
        assert_eq!(actual.contains("  "), !strip);
    }
}

#[test]
fn selected_copy_path_refuses_adjacent_selection_families() {
    for version in ["1.0", "2.0"] {
        for select in [
            "",
            "current()/a",
            "//a/*",
            "a//b//c",
            "a/",
            "/*",
            "a/*/b",
            "p:a",
            "a[1]",
            "@id",
            "namespace::*",
            "$v",
            "document('x')",
            "a | b",
            "./a",
            "a/../b",
        ] {
            let failure = program(version, select, false).unwrap_err();
            assert_eq!(failure.category, FailureCategory::Unsupported, "{select}");
            assert_eq!(failure.code, "FXAR0031");
            assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_copy_path_control_failures_allow_reuse() {
    for select in [
        "a/b",
        "*",
        "'literal'",
        "a/*",
        "/r/group/a/*",
        "//a/b",
        ".",
        "/",
    ] {
        assert_copy_controls(select);
    }
}

#[test]
fn selected_copy_direct_current_and_root_remain_distinct() {
    let input = Document::from_parsed(parse_document("urn:direct-copy",
        br#"<!--top--><r><group xmlns:p="urn:p" p:id="v">  <a>A</a>  </group><outside>B</outside></r><?end x?>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            let current = execute(
                &program(version, ".", strip).unwrap(),
                &input,
                "current",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            assert!(
                current.contains("<group")
                    && current.contains("xmlns:p=\"urn:p\"")
                    && current.contains("p:id=\"v\"")
            );
            assert!(!current.contains("outside") && !current.contains("<!--top-->"));
            assert_eq!(
                execute(
                    &program(version, "current()", strip).unwrap(),
                    &input,
                    "current-call",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                current
            );
            let root = execute(
                &program(version, "/", strip).unwrap(),
                &input,
                "root",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            assert!(
                root.contains("<!--top--><r>")
                    && root.contains("<outside>B</outside>")
                    && root.contains("<?end x?>")
            );
            assert_eq!(current.contains("  "), !strip);
            assert_eq!(root.contains("  "), !strip);
        }
    }
    assert_copy_controls("current()");
    for select in ["current(1)", "current()/a", "a[current()]", "current() | ."] {
        assert_eq!(
            program("2.0", select, false).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_copy_child_comments_preserve_order_focus_and_controls() {
    let input = Document::from_parsed(parse_document("urn:comment-copy",
        br"<!--document--><r><!--root--><group> text <!--one--><a><!--nested--></a><!--two--><?omit x?></group></r>",
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            for (select, expected) in [
                ("comment()", "<out><!--one--><!--two--></out>"),
                ("a/comment()", "<out><!--nested--></out>"),
                ("/r/comment()", "<out><!--root--></out>"),
                ("/comment()", "<out><!--document--></out>"),
                ("missing/comment()", "<out></out>"),
            ] {
                assert_eq!(
                    execute(
                        &program(version, select, strip).unwrap(),
                        &input,
                        "comment-copy",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for select in [
            "//comment()",
            "a//comment()",
            "comment()[1]",
            "comment('x')",
            "text()",
            "processing-instruction()",
            "a/comment()/..",
        ] {
            assert_eq!(
                program(version, select, false).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    assert_copy_controls("comment()");
    assert_copy_controls("/r/group/comment()");
}

#[test]
fn selected_copy_interior_descendants_preserve_focus_order_and_views() {
    let input = Document::from_parsed(parse_document("urn:interior-desc-copy",
        br#"<r><group><a><b>1</b><a><b>2</b></a><b>3</b><p:b xmlns:p="urn:p">omit</p:b></a></group><a><b>outside</b></a></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            for (select, expected) in [
                ("a//b", "<out><b>1</b><b>2</b><b>3</b></out>"),
                ("/r/group/a//b", "<out><b>1</b><b>2</b><b>3</b></out>"),
                ("a//a/b", "<out><b>2</b></out>"),
                ("/r/a//b", "<out><b>outside</b></out>"),
                ("missing//b", "<out></out>"),
            ] {
                assert_eq!(
                    execute(
                        &program(version, select, strip).unwrap(),
                        &input,
                        "interior-desc",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for select in ["a//b//c", "a//*", "a//b[1]", "a//comment()", "a///b"] {
            assert_eq!(
                program(version, select, false).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    assert_copy_controls("a//b");
    assert_copy_controls("/r/group/a//b");
}

#[test]
fn selected_copy_root_descendants_preserve_order_names_and_views() {
    let input = Document::from_parsed(parse_document("urn:root-desc-copy",
        br#"<r><group/><a><b>1</b><a><b>2</b></a><b>3</b><p:b xmlns:p="urn:p">omit</p:b></a><a><b>  <c/>  </b></a></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            let compiled = program(version, "//a/b", strip).unwrap();
            let actual = execute(
                &compiled,
                &input,
                "root-desc",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            let tail = if strip {
                "<b><c></c></b>"
            } else {
                "<b>  <c></c>  </b>"
            };
            assert_eq!(actual, format!("<out><b>1</b><b>2</b><b>3</b>{tail}</out>"));
        }
        let compiled = program(version, "//missing/b", false).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input,
                "empty",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "<out></out>"
        );
    }
}

#[test]
fn selected_copy_final_wildcard_preserves_child_order_root_focus_and_views() {
    let source = Document::from_parsed(parse_document(
        "urn:final-wildcard", br#"<r><group><a>omit<!--omit--><?omit x?><b xmlns:p="urn:p" p:id="1">  <p:c/>  </b><z/></a></group></r>"#,
        super::super::super::XML_LIMITS,
    ).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            for select in ["a/*", "/r/group/a/*", " /r/group/a/* "] {
                let compiled = program(version, select, strip).unwrap();
                let actual = execute(
                    &compiled,
                    &source,
                    "wildcard-path",
                    &mut InvocationControl::unbounded(),
                )
                .unwrap();
                assert!(!actual.contains("omit"));
                assert!(actual.contains("xmlns:p=\"urn:p\"") && actual.contains("p:id=\"1\""));
                assert!(actual.find("<b ").unwrap() < actual.find("<z").unwrap());
                assert_eq!(actual.contains("  "), !strip);
            }
        }
        for select in ["missing/*", "/r/missing/*", "r/group/a/*"] {
            let compiled = program(version, select, false).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source,
                    "empty",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "<out></out>"
            );
        }
    }
}

#[test]
fn selected_copy_string_literals_are_text_not_markup() {
    for version in ["1.0", "2.0", "3.0"] {
        for (select, expected) in [
            ("'hello'", "<out>hello</out>"),
            ("&quot;hello&quot;", "<out>hello</out>"),
            ("''", "<out></out>"),
            ("'&lt;a&gt;&amp;é'", "<out>&lt;a&gt;&amp;é</out>"),
            ("'say &quot;yes&quot;'", "<out>say \"yes\"</out>"),
        ] {
            let compiled = program(version, select, false).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "literal",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for select in [
            "'a''b'",
            "'a' | 'b'",
            "'unclosed",
            "1.5",
            "true(1)",
            "1+1",
            "$v",
        ] {
            let error = program(version, select, false).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{select}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

fn assert_copy_controls(select: &str) {
    let compiled = program("1.0", select, false).unwrap();
    let source = source();
    let mut measured = InvocationControl::unbounded();
    let expected = execute(&compiled, &source, "measure", &mut measured).unwrap();
    let required = measured.consumed(WorkDomain::ResultNode);
    assert!(required > 0);
    for budget in [required - 1, required] {
        let mut limits = WorkLimits::unbounded();
        limits.result_nodes = budget;
        let result = execute(
            &compiled,
            &source,
            "budget",
            &mut InvocationControl::new(CancellationToken::new(), limits),
        );
        if budget == required {
            assert_eq!(result.unwrap(), expected);
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
    }
    let mut cancelled =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XsltInstruction, 1);
    assert!(
        execute(&compiled, &source, "cancel", &mut cancelled)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            &compiled,
            &source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn selected_copy_integer_constants_use_exact_bounded_argument_domain() {
    for version in ["1.0", "2.0", "3.0"] {
        for (select, expected) in [
            ("32", "32"),
            ("0", "0"),
            ("-0", "0"),
            ("00032", "32"),
            ("-00032", "-32"),
            ("2147483647", "2147483647"),
            ("-2147483648", "-2147483648"),
            (" 32 ", "32"),
        ] {
            assert_eq!(
                execute(
                    &program(version, select, false).unwrap(),
                    &source(),
                    "integer-copy",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                format!("<out>{expected}</out>")
            );
        }
        for select in [
            "2147483648",
            "-2147483649",
            "+1",
            "1.5",
            "1e2",
            "1+1",
            "number('1')",
            "--1",
            "- 1",
            "9007199254740993",
        ] {
            assert_eq!(
                program(version, select, false).unwrap_err().category,
                FailureCategory::Unsupported,
                "{select}"
            );
        }
    }
    assert_copy_controls("32");
    assert_copy_controls("-2147483648");
}

#[test]
fn selected_copy_boolean_constants_share_atomic_copy_and_controls() {
    for version in ["1.0", "2.0", "3.0"] {
        for (select, expected) in [
            ("true()", "<out>true</out>"),
            (" false() ", "<out>false</out>"),
        ] {
            let compiled = program(version, select, false).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "boolean-copy",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for select in [
            "true(1)",
            "false(0)",
            "not(false())",
            "true() or false()",
            "1.5",
            "$v",
            "boolean('x')",
        ] {
            let error = program(version, select, false).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
    assert_copy_controls("true()");
    assert_copy_controls("false()");
}

#[test]
fn selected_copy_wildcard_preserves_focus_order_subtrees_and_views() {
    let source = Document::from_parsed(parse_document(
        "urn:wildcard-source",
        br#"<r><group>omit<!--omit--><?omit x?><a xmlns:p="urn:p" p:id="v">  <p:b/>  <!--keep--><?keep x?></a><z/></group></r>"#,
        super::super::super::XML_LIMITS,
    ).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            for select in ["*", " * "] {
                let compiled = program(version, select, strip).unwrap();
                let actual = execute(
                    &compiled,
                    &source,
                    "wildcard",
                    &mut InvocationControl::unbounded(),
                )
                .unwrap();
                assert!(!actual.contains("omit"));
                assert!(!actual.contains("<group"));
                assert!(actual.contains("xmlns:p=\"urn:p\"") && actual.contains("p:id=\"v\""));
                assert!(actual.contains("<!--keep--><?keep x?>"));
                assert!(actual.find("<a ").unwrap() < actual.find("<z").unwrap());
                assert_eq!(actual.contains("  "), !strip);
            }
        }
        let empty = program(version, "*", false).unwrap();
        let empty_source = Document::from_parsed(
            parse_document(
                "urn:empty",
                b"<r><group>text</group></r>",
                super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            execute(
                &empty,
                &empty_source,
                "empty",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "<out></out>"
        );
    }
}

#[test]
fn selected_b24_processing_instruction_copy() {
    let input=Document::from_parsed(parse_document("urn:b24-copy-pi",b"<?b-pi before?><r><group> <?b-pi direct?><?B-pi wrong?><nested><?b-pi deep?></nested></group></r><?b-pi after?>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            for (selector, expected) in [
                (
                    "./processing-instruction()",
                    "<out><?b-pi direct?><?B-pi wrong?></out>",
                ),
                (
                    "./processing-instruction('b-pi')",
                    "<out><?b-pi direct?></out>",
                ),
                (
                    "//processing-instruction('b-pi')",
                    "<out><?b-pi before?><?b-pi direct?><?b-pi deep?><?b-pi after?></out>",
                ),
                (
                    "./processing-instruction(&quot;b-pi&quot;)",
                    "<out><?b-pi direct?></out>",
                ),
                ("//processing-instruction('missing')", "<out></out>"),
            ] {
                let compiled = program(version, selector, strip).unwrap();
                let mut measured = InvocationControl::unbounded();
                assert_eq!(
                    execute(&compiled, &input, "copy", &mut measured).unwrap(),
                    expected
                );
                for domain in [
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::ResultNode,
                    WorkDomain::ResultTextByte,
                ] {
                    let used = measured.consumed(domain);
                    if domain == WorkDomain::ResultTextByte && selector.contains("missing") {
                        continue;
                    }
                    assert!(used > 0, "{domain:?}");
                    for limit in [used - 1, used] {
                        let mut limits = WorkLimits::unbounded();
                        match domain {
                            WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                            WorkDomain::ResultNode => limits.result_nodes = limit,
                            WorkDomain::ResultTextByte => limits.result_text_bytes = limit,
                            _ => unreachable!(),
                        }
                        let result = execute(
                            &compiled,
                            &input,
                            "limit",
                            &mut InvocationControl::new(CancellationToken::new(), limits),
                        );
                        if limit == used {
                            assert_eq!(result.unwrap(), expected);
                        } else {
                            assert!(result.unwrap_err().contains("FXCT0002"));
                        }
                    }
                }
                let mut cancelled = InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0);
                assert!(
                    execute(&compiled, &input, "cancel", &mut cancelled)
                        .unwrap_err()
                        .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for excluded in [
            "./processing-instruction()[1]",
            "//processing-instruction()",
            "//processing-instruction('b-pi')[1]",
            "//x//processing-instruction('b-pi')",
            "./processing-instruction($v)",
            "//processing-instruction('p:name')",
        ] {
            assert_eq!(
                program(version, excluded, false).unwrap_err().category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_copy_qualified_children_and_unions_use_expanded_names() {
    let source = Document::from_parsed(
        parse_document(
            "urn:copy-names",
            br#"<r><z:a xmlns:z="urn:a">A</z:a><a>B</a><a xmlns="urn:other">wrong</a>
            <b><a>nested</a><z:a xmlns:z="urn:a">C</z:a><z:a xmlns:z="urn:other">wrong</z:a>
            <b><z:a xmlns:z="urn:a">deep</z:a></b></b></r>"#,
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let compile = |version: &str, select: &str| {
        let style = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:a" xmlns:q="urn:a" exclude-result-prefixes="p q">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="r"><out><xsl:copy-of select="{select}"/></out></xsl:template>
        </xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &style)])
    };
    for version in ["1.0", "2.0", "3.0"] {
        for (select, expected) in [
            (
                "a | p:a",
                r#"<out><z:a xmlns:z="urn:a">A</z:a><a>B</a></out>"#,
            ),
            ("p:a|q:a", r#"<out><z:a xmlns:z="urn:a">A</z:a></out>"#),
            ("b/p:a", r#"<out><z:a xmlns:z="urn:a">C</z:a></out>"#),
        ] {
            let compiled = compile(version, select).unwrap();
            let run = |control: &mut InvocationControl| {
                execute(&compiled, &source, "copy-union", control)
            };
            let mut measured = InvocationControl::unbounded();
            assert_eq!(run(&mut measured).unwrap(), expected);
            let used = measured.consumed(WorkDomain::ResultNode);
            let mut limits = WorkLimits::unbounded();
            limits.result_nodes = used - 1;
            assert!(
                run(&mut InvocationControl::new(
                    CancellationToken::new(),
                    limits
                ))
                .unwrap_err()
                .contains("FXCT0002")
            );
            assert!(
                run(&mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1))
                .unwrap_err()
                .contains("FXCT0001")
            );
            let mut exact = WorkLimits::unbounded();
            exact.result_nodes = used;
            assert_eq!(
                run(&mut InvocationControl::new(CancellationToken::new(), exact)).unwrap(),
                expected
            );
        }
        for select in [
            "b/x:a",
            "b/p:a[1]",
            "/b/p:a",
            "b/b/p:a",
            "p:b/a",
            "b/@p:a",
            "b/p:a|a",
            "a|x:a",
            "p:a|@a",
            "p:a|*",
            "p:a|q:a|a",
            "p:a|a/b",
            "p:a|a[1]",
            "p:a|document('x')",
        ] {
            let error = compile(version, select).unwrap_err();
            assert_eq!(error.code, "FXAR0031", "{select}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_copy_relative_descendant_stays_within_each_focus() {
    let input=Document::from_parsed(parse_document("urn:relative-copy",
        b"<r><b>outside</b><group><b>1</b><a><b>  <n/>  </b></a></group><group/><group><b>3</b></group></r>",
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for (strip, expected) in [
        (false, "<out><b>1</b><b>  <n></n>  </b><b>3</b></out>"),
        (true, "<out><b>1</b><b><n></n></b><b>3</b></out>"),
    ] {
        let compiled = program("1.0", ".//b", strip).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input,
                "relative",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:copy-of select=".//b"/></out></xsl:template></xsl:stylesheet>"#;
    let root = selected(&[(PRINCIPAL, sheet)]).unwrap();
    assert_eq!(
        execute(&root, &input, "root", &mut InvocationControl::unbounded()).unwrap(),
        "<out><b>outside</b><b>1</b><b>  <n></n>  </b><b>3</b></out>"
    );
    assert_copy_controls(".//b");
    for path in [
        ".//*",
        ".//@id",
        ".//b[1]",
        ".//b/c",
        ".//p:b",
        ".//é",
        "&#xA0;.//b",
    ] {
        assert_eq!(
            program("1.0", path, false).unwrap_err().code,
            "FXAR0031",
            "{path}"
        );
    }
    assert_eq!(program("2.0", ".//b", false).unwrap_err().code, "FXAR0031");
    assert_eq!(
        program("1.0", &format!(".//{}", "x".repeat(4094)), false)
            .unwrap_err()
            .code,
        "FXAR0031"
    );
}

#[test]
fn sole_literal_attribute_copy_preserves_names_and_charges_each_value() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="doc"><out> <xsl:copy-of select="@*"/> </out></xsl:template>
    </xsl:stylesheet>"#;
    let program = selected(&[(PRINCIPAL, sheet)]).unwrap();
    let input = |xml: &str| {
        Document::from_parsed(
            parse_document("urn:attr", xml.as_bytes(), super::super::super::XML_LIMITS).unwrap(),
        )
        .unwrap()
    };
    let doc =
        input("<doc id='é' xml:lang='fr' xmlns:p='urn:p' p:x='中'><child ignored='yes'/></doc>");
    let expected = r#"<out xmlns:ns0="urn:p" id="é" xml:lang="fr" ns0:x="中"></out>"#;
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(&program, &doc, "attrs", &mut measured).unwrap(),
        expected
    );
    assert_eq!(measured.consumed(WorkDomain::ResultTextByte), 7);
    assert_eq!(measured.consumed(WorkDomain::ResultNode), 4);
    for (nodes, bytes) in [(3, 7), (4, 6), (4, 0), (4, 7)] {
        let mut control = InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                result_nodes: nodes,
                result_text_bytes: bytes,
                ..WorkLimits::unbounded()
            },
        );
        let result = execute(&program, &doc, "limit", &mut control);
        if (nodes, bytes) == (4, 7) {
            assert_eq!(result.unwrap(), expected);
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
    }
    let mut cancel =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 1);
    assert!(
        execute(&program, &doc, "cancel", &mut cancel)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            &program,
            &input("<doc/>"),
            "empty",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "<out></out>"
    );
    assert_eq!(
        execute(&program, &doc, "reuse", &mut InvocationControl::unbounded()).unwrap(),
        expected
    );
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("@*", "@p:id"),
        sheet.replace("@*", "@id/foo"),
        sheet.replace("@*", "@*|*"),
        sheet.replace("<out>", "<out a='x'>"),
        sheet.replace("<out>", "<out>text"),
        sheet.replace("</out>", "<n/></out>"),
        sheet.replace("<xsl:template ", "<xsl:template xml:space='preserve' "),
        sheet
            .replace("<out>", "<xsl:copy>")
            .replace("</out>", "</xsl:copy>"),
        sheet
            .replace("<out>", "<xsl:element name='out'>")
            .replace("</out>", "</xsl:element>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn sole_literal_attribute_copy_selects_one_unqualified_name() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="xml" omit-xml-declaration="yes"/>
    <xsl:template match="doc"><out><xsl:copy-of select="@level"/></out></xsl:template></xsl:stylesheet>"#;
    let compiled = selected(&[(PRINCIPAL, sheet)]).unwrap();
    let input = |attrs: &str| {
        Document::from_parsed(
            parse_document(
                "urn:named",
                format!("<doc xmlns:p='urn:p' p:level='other' ignored='no' {attrs}/>").as_bytes(),
                super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap()
    };
    let doc = input("level='é'");
    let expected = r#"<out level="é"></out>"#;
    for bytes in [1, 2] {
        let mut control = InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                result_text_bytes: bytes,
                ..WorkLimits::unbounded()
            },
        );
        let result = execute(&compiled, &doc, "limit", &mut control);
        if bytes == 1 {
            assert!(result.unwrap_err().contains("FXCT0002"));
        } else {
            assert_eq!(result.unwrap(), expected);
            assert_eq!(control.consumed(WorkDomain::ResultTextByte), 2);
        }
    }
    let mut cancel =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 0);
    assert!(
        execute(&compiled, &doc, "cancel", &mut cancel)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            &compiled,
            &input(""),
            "absent",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "<out></out>"
    );
    assert_eq!(
        execute(
            &compiled,
            &doc,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("<out>", "<out a='1'>"),
        sheet.replace("</out>", "text</out>"),
        sheet.replace("@level", &format!("@{}", "a".repeat(4096))),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_local_name_copy_filters_children_and_preserves_bindings() {
    let input = Document::from_parsed(parse_document("urn:local-copy",
        br#"<r><group xmlns:u="urn:unused"><item>first</item><p:item xmlns:p="urn:p" p:key="v">  <p:b/>  </p:item><other><item>omit</item></other></group><group/><group><item xmlns="urn:last">last</item></group></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for strip in [false, true] {
        let compiled = program("1.0", "*[local-name()='item']", strip).unwrap();
        let mut measured = InvocationControl::unbounded();
        let expected = execute(&compiled, &input, "local-copy", &mut measured).unwrap();
        assert!(expected.contains(r#"xmlns:u="urn:unused""#));
        assert!(expected.contains(r#"xmlns:p="urn:p""#) && expected.contains(r#"p:key="v""#));
        assert!(expected.contains(r#"xmlns="urn:last""#));
        assert!(!expected.contains("omit") && !expected.contains("<other"));
        let middle = expected.find("<p:item").unwrap();
        assert!(
            expected.find("first").unwrap() < middle
                && middle < expected.find("last</item>").unwrap()
        );
        assert_eq!(expected.contains("  "), !strip);
        for domain in [
            WorkDomain::XPathNodeVisit,
            WorkDomain::XPathOperation,
            WorkDomain::ResultNode,
            WorkDomain::ResultTextByte,
        ] {
            let used = measured.consumed(domain);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                    WorkDomain::XPathOperation => limits.xpath_operations = limit,
                    WorkDomain::ResultNode => limits.result_nodes = limit,
                    WorkDomain::ResultTextByte => limits.result_text_bytes = limit,
                    _ => unreachable!(),
                }
                let outcome = execute(
                    &compiled,
                    &input,
                    "limit",
                    &mut InvocationControl::new(CancellationToken::new(), limits),
                );
                if limit == used {
                    assert_eq!(outcome.unwrap(), expected);
                } else {
                    assert!(outcome.unwrap_err().contains("FXCT0002"));
                }
            }
        }
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 1);
        assert!(
            execute(&compiled, &input, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &compiled,
                &input,
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn local_name_copy_excludes_other_axes_and_predicate_forms() {
    program("1.0", "*[local-name()=&quot;x&quot;]", false).unwrap();
    for path in [
        "*[local-name(.)='x']",
        "@*[local-name()='x']",
        "//*[local-name()='x']",
        "*[local-name()='x'][1]",
        "*[local-name()='x']|y",
        "*[local-name()=$x]",
        "*[local-name()='p:x']",
        "*[local-name()='é']",
    ] {
        assert_eq!(
            program("1.0", path, false).unwrap_err().code,
            "FXAR0031",
            "{path}"
        );
    }
    assert_eq!(
        program("2.0", "*[local-name()='x']", false)
            .unwrap_err()
            .code,
        "FXAR0031"
    );
}

#[path = "selected_copy_path_tests/wildcard_union.rs"]
mod wildcard_union;

#[test]
fn negated_child_union_copies_the_first_numeric_value_in_document_order() {
    let source = Document::from_parsed(
        parse_document(
            "urn:union",
            b"<r><group><b>2.5</b><a>9</a><a>3</a><zero>0</zero><bad>x</bad></group></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (selector, text) in [
        ("-(a|b)", "-2.5"),
        ("-(b|a)", "-2.5"),
        ("-(a|a)", "-9"),
        ("-(unknown|missing)", "NaN"),
        ("-(bad|missing)", "NaN"),
        ("-(zero|bad)", "0"),
    ] {
        let compiled = program("1.0", selector, false).unwrap();
        let expected = format!("<out>{text}</out>");
        assert_eq!(
            execute(
                &compiled,
                &source,
                "union",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    assert_copy_controls("-(a|b)");
    for selector in [
        "-(a|b|c)",
        "-(p:a|b)",
        "-(a/text()|b)",
        "-($x|b)",
        "-(a|b[1])",
        "+(a|b)",
    ] {
        assert_eq!(
            program("1.0", selector, false).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    assert_eq!(
        program("2.0", "-(a|b)", false).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn computed_parent_attribute_union_copies_in_source_order_once() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="doc"><xsl:element name="item"><xsl:copy-of select="@x|@z"/></xsl:element></xsl:template>
        </xsl:stylesheet>"#;
    let doc = Document::from_parsed(
        parse_document(
            "urn:attrs",
            "<doc z='水' y='omit' x='é'/>".as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (expr, expected, bytes) in [
        ("@x|@z", r#"<item z="水" x="é"></item>"#, 5usize),
        ("@x|@x", r#"<item x="é"></item>"#, 2),
        ("@a|@b", "<item></item>", 0),
    ] {
        let xml = sheet.replace("@x|@z", expr);
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        for limit in [bytes.saturating_sub(1), bytes] {
            let mut limits = WorkLimits::unbounded();
            limits.result_text_bytes = limit;
            let result = execute(
                &program,
                &doc,
                "limit",
                &mut InvocationControl::new(CancellationToken::new(), limits),
            );
            if limit == bytes {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 0);
        assert!(
            execute(&program, &doc, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(&program, &doc, "reuse", &mut InvocationControl::unbounded()).unwrap(),
            expected
        );
    }
    for (old, new) in [
        ("1.0", "2.0"),
        ("@x|@z", "@x|@*"),
        ("@x|@z", "@x|@y|@z"),
        ("@x|@z", "@x|@p:z"),
        ("<xsl:copy-of ", "x<xsl:copy-of "),
        ("<xsl:element ", "<xsl:element namespace='urn:x' "),
    ] {
        let xml = sheet.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
