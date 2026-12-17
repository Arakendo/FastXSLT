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
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{whitespace}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/group"><xsl:for-each select="{select}"><xsl:value-of select="position()"/><xsl:text>/</xsl:text><xsl:value-of select="last()"/><xsl:text>:</xsl:text><xsl:value-of select="."/><xsl:text>;</xsl:text></xsl:for-each><xsl:text>|</xsl:text><xsl:value-of select="position()"/><xsl:text>/</xsl:text><xsl:value-of select="last()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        ),
    )])
}

fn source() -> Document {
    Document::from_parsed(parse_document("urn:descendant-source",
        br#"<r><a>A</a><group> <a>B</a> <nested><a>C</a></nested> </group><a>D</a><p:a xmlns:p="urn:p">EXCLUDED</p:a></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap()
}

#[test]
fn selected_descendant_iteration_roots_order_focus_and_views() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            for (select, expected) in [
                ("//a", "1/4:A;2/4:B;3/4:C;4/4:D;|1/1"),
                ("//missing", "|1/1"),
                (".//a", "1/2:B;2/2:C;|1/1"),
                (".//group", "|1/1"),
                (".//missing", "|1/1"),
                (
                    "//group",
                    if strip {
                        "1/1:BC;|1/1"
                    } else {
                        "1/1: B C ;|1/1"
                    },
                ),
            ] {
                let compiled = program(version, select, strip).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &source(),
                        "descendant",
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
fn selected_descendant_iteration_keeps_adjacent_grammar_guarded() {
    for select in [
        "//",
        "//a/b/c",
        "a//b/c",
        ".//a/b",
        ".//*",
        ".//a[1]",
        "//*[1]",
        "//p:a",
        "//a[1]",
        "//a | //b[1]",
        "//a/@id[1]",
        "//a()",
        "document('x')//a",
    ] {
        let failure = program("2.0", select, false).unwrap_err();
        assert_eq!(failure.category, FailureCategory::Unsupported, "{select}");
        assert_eq!(failure.code, "FXAR0031");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_descendant_iteration_controls_and_reuse() {
    for select in ["//a", "*", "/r/a", "nested/*", "/r/group/*", ".//a"] {
        assert_iteration_controls(select);
    }
}

#[test]
fn selected_rooted_iteration_distinguishes_absolute_paths() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            for (select, expected) in [
                ("/r/a", "1/2:A;2/2:D;|1/1"),
                ("/r/group/nested/a", "1/1:C;|1/1"),
                ("r/a", "|1/1"),
                ("/r/missing", "|1/1"),
            ] {
                let compiled = program(version, select, strip).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &source(),
                        "rooted",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for select in ["/", "/r/", "/r/*/a", "/r/a[1]", "/r//a", "/p:r/a", "/r/@id"] {
            let error = program(version, select, false).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

fn assert_iteration_controls(select: &str) {
    let compiled = program("2.0", select, true).unwrap();
    assert_program_controls(&compiled, &source());
}

fn assert_program_controls(compiled: &StylesheetProgram, source: &Document) {
    let mut measured = InvocationControl::unbounded();
    let expected = execute(compiled, source, "measure", &mut measured).unwrap();
    let required = measured.consumed(WorkDomain::XPathNodeVisit);
    assert!(required > 1);
    for budget in [required - 1, required] {
        let mut limits = WorkLimits::unbounded();
        limits.xpath_node_visits = budget;
        let result = execute(
            compiled,
            source,
            "budget",
            &mut InvocationControl::new(CancellationToken::new(), limits),
        );
        if budget == required {
            assert_eq!(result.unwrap(), expected);
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
    }
    let mut cancelled = InvocationControl::unbounded()
        .cancelling_on_charge(WorkDomain::XPathNodeVisit, (required - 1).min(3));
    assert!(
        execute(compiled, source, "cancel", &mut cancelled)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            compiled,
            source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn selected_wildcard_iteration_uses_element_children_and_restores_focus() {
    let input = Document::from_parsed(parse_document("urn:wildcard-iteration",
        br#"<r><group>omit<!--omit--><?omit x?><a>A</a><p:a xmlns:p="urn:p">B</p:a><nested> <a>C</a> </nested></group><group/></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            for path in ["*", "./*"] {
                let compiled = program(version, path, strip).unwrap();
                let expected = if strip {
                    "1/3:A;2/3:B;3/3:C;|1/2|2/2"
                } else {
                    "1/3:A;2/3:B;3/3: C ;|1/2|2/2"
                };
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "wildcard",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for select in [
            "r/*/a",
            "*/a",
            "@*[1]",
            "namespace::*[1]",
            "*[1]",
            "./*[1]",
            "./*/a",
        ] {
            let error = program(version, select, false).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_final_wildcard_iteration_preserves_focus_and_effective_children() {
    let input = Document::from_parsed(parse_document("urn:final-wildcard-iteration",
        br#"<r><group><box>omit<!--omit--><?omit x?><a>A</a><p:a xmlns:p="urn:p">B</p:a><nested> <a>C</a> </nested></box></group></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            for select in ["box/*", "/r/group/box/*"] {
                let compiled = program(version, select, strip).unwrap();
                let expected = if strip {
                    "1/3:A;2/3:B;3/3:C;|1/1"
                } else {
                    "1/3:A;2/3:B;3/3: C ;|1/1"
                };
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "final-wildcard",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for select in ["missing/*", "/r/missing/*", "r/group/box/*"] {
            let compiled = program(version, select, false).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "empty",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "|1/1"
            );
        }
    }
}

#[test]
fn b34_iteration_filters_nested_children_by_attribute_literal() {
    let input=Document::from_parsed(parse_document("urn:filter",
        br#"<r><group><p><a k="v">A</a><a>X</a><a k="">E</a></p><p><a k="V">Y</a><a k="v">B</a></p></group></r>"#,super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0"] {
        for (select, expected) in [
            ("p/a[@k = 'v']", "1/2:A;2/2:B;|1/1"),
            ("p/a[@k&#x9;=&#xA;&quot;v&quot;]", "1/2:A;2/2:B;|1/1"),
            ("p/a[@k='']", "1/1:E;|1/1"),
            ("p/a[@missing='']", "|1/1"),
        ] {
            let compiled = program(version, select, false).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "filter",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{select}"
            );
        }
        for expr in [
            "p/a/b[@k='v']",
            "p/*[@k='v']",
            "p/a[@q:k='v']",
            "p/a[@k!='v']",
            "p/a[@k='v'][1]",
            "p/a[@k=$v]",
        ] {
            assert_eq!(
                program(version, expr, false).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expr}"
            );
        }
    }
    assert_iteration_controls("p/a[@k = 'v']");
}

#[test]
fn mixed_child_iteration_preserves_order_visibility_and_shallow_copy() {
    for version in ["1.0", "2.0", "3.0"] {
        for path in ["*|text()", "text() | *"] {
            for (strip, expected) in [
                (false, "1/5: ;2/5:B;3/5: ;4/5:C;5/5: ;|1/1"),
                (true, "1/2:B;2/2:C;|1/1"),
            ] {
                let compiled = program(version, path, strip).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &source(),
                        "union",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
    }
    assert_iteration_controls("*|text()");
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="r"><out><xsl:for-each select="*|text()"><xsl:copy/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let input = Document::from_parsed(
        parse_document(
            "urn:mixed",
            b"<r>A<!--omit--><b n='skip'>nested</b><?skip data?>Z</r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let compiled = selected(&[(PRINCIPAL, sheet)]).unwrap();
    assert_eq!(
        execute(
            &compiled,
            &input,
            "copy",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "<out>A<b></b>Z</out>"
    );
    let sorted = sheet.replace("<xsl:copy/>", "<xsl:sort/><xsl:copy/>");
    assert_eq!(
        selected(&[(PRINCIPAL, &sorted)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
    for excluded in [
        "text()|text()",
        "*|comment()",
        "*|text()|node()",
        "*|text()[1]",
    ] {
        assert_eq!(
            program("1.0", excluded, false).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    let exact = format!("*{}|text()", " ".repeat(4088));
    assert!(program("1.0", &exact, false).is_ok());
    assert_eq!(
        program("1.0", &exact.replace('|', " |"), false)
            .unwrap_err()
            .category,
        FailureCategory::Unsupported
    );
}

#[test]
fn explicit_wildcard_preserves_iteration_limits_and_duplicate_local_diagnostics() {
    assert_iteration_controls("./*");
    for path in ["*", "./*"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
            <xsl:template match="/"><xsl:variable name="v">outer</xsl:variable>
            <out><xsl:for-each select="{path}"><xsl:variable name="v">inner</xsl:variable></xsl:for-each></out>
            </xsl:template></xsl:stylesheet>"#
        );
        let error = selected(&[(PRINCIPAL, &xml)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Invalid);
        assert_eq!(error.code, "FXST0017");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

fn variable_program(
    version: &str,
    top: &str,
    body: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    selected(&[(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/>{top}<xsl:template match="/r">{body}</xsl:template></xsl:stylesheet>"#
        ),
    )])
}

#[test]
fn local_child_iteration_keeps_lexical_selection_and_restores_focus() {
    let compiled = variable_program("1.0", "", r#"<xsl:variable name="v" select="a"/><out>
        <xsl:for-each select="$v"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>
        <xsl:value-of select="name()"/>|<xsl:for-each select="$v"><xsl:value-of select="."/></xsl:for-each>
    </out>"#).unwrap();
    for (xml, expected) in [
        ("<r><a>A</a><b/><a>B</a></r>", "1/2:A;2/2:B;r|AB"),
        ("<r/>", "r|"),
        ("<r><a>C</a></r>", "1/1:C;r|C"),
    ] {
        let input = Document::from_parsed(
            parse_document("urn:local", xml.as_bytes(), super::super::super::XML_LIMITS).unwrap(),
        )
        .unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input,
                "local",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        assert_program_controls(&compiled, &input);
    }
}

#[test]
fn local_child_iteration_requires_proven_source_slot() {
    let local = r#"<xsl:variable name="v" select="a"/>"#;
    let read = r#"<xsl:for-each select="$v"/>"#;
    for (edition, top, prefix, iteration) in [
        ("2.0", "", local, read),
        ("1.0", local, "", read),
        ("1.0", local, local, read),
        ("1.0", "", r#"<xsl:param name="v" select="'A'"/>"#, read),
        (
            "1.0",
            "",
            r#"<xsl:variable name="v">text</xsl:variable>"#,
            read,
        ),
        (
            "1.0",
            "",
            r#"<xsl:variable name="n" select="a"/><xsl:variable name="v" select="$n"/>"#,
            read,
        ),
        ("1.0", "", r#"<xsl:variable name="v" select="a/b"/>"#, read),
        (
            "1.0",
            "",
            r#"<out><xsl:variable name="v" select="a"/></out><xsl:variable name="v" select="'text'"/>"#,
            read,
        ),
        (
            "1.0",
            "",
            local,
            r#"<xsl:for-each select="$v"><xsl:sort select="."/></xsl:for-each>"#,
        ),
    ] {
        let failure = variable_program(edition, top, &format!("{prefix}{iteration}")).unwrap_err();
        assert_eq!(failure.category, FailureCategory::Unsupported, "{prefix}");
        assert_eq!(failure.code, "FXAR0031");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn local_numeric_iteration_sorts_stably_and_restores_focus() {
    let input = Document::from_parsed(
        parse_document(
            "urn:sort",
            b"<r><g><a>02</a><a>bad</a></g><g><a>10</a><a>2</a></g></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (control, expected) in [
        (r#"order="descending""#, "1:10;2:02;3:2;4:bad;r"),
        (r#"select=".""#, "1:bad;2:02;3:2;4:10;r"),
    ] {
        let program = variable_program(
            "1.0",
            "",
            &format!(
                r#"<xsl:variable name="items" select="g/a"/>
          <out><xsl:for-each select="$items"><xsl:sort data-type="number" {control}/>
            <xsl:value-of select="position()"/>:<xsl:value-of select="."/>;</xsl:for-each>
          <xsl:value-of select="name()"/></out>"#
            ),
        )
        .unwrap();
        assert_eq!(
            execute(
                &program,
                &input,
                "sort",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        assert_program_controls(&program, &input);
    }
}

#[test]
fn local_numeric_iteration_excludes_other_keys_and_value_kinds() {
    let numeric = r#"<xsl:sort data-type="number"/>"#;
    for (path, keys) in [
        ("g/a", r#"<xsl:sort data-type="text"/>"#),
        ("g/a", r#"<xsl:sort data-type="number" select="@k"/>"#),
        ("g/a", r#"<xsl:sort data-type="number" lang="en"/>"#),
        (
            "g/a",
            r#"<xsl:sort data-type="number" case-order="upper-first"/>"#,
        ),
        (
            "g/a",
            r#"<xsl:sort data-type="number"/><xsl:sort data-type="number"/>"#,
        ),
        ("g//a", numeric),
        ("*[1]", numeric),
        ("'string'", numeric),
    ] {
        let failure = variable_program("1.0", "", &format!(r#"<xsl:variable name="v" select="{path}"/><xsl:for-each select="$v">{keys}</xsl:for-each>"#)).unwrap_err();
        assert_eq!(
            failure.category,
            FailureCategory::Unsupported,
            "{path} {keys}"
        );
        assert_eq!(failure.code, "FXAR0031");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}
