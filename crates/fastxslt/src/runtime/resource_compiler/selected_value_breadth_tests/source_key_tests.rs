//! Bounded selected key-value consumers; shared indexing remains authoritative.
use super::source_arithmetic::measured_controls;
use super::*;

#[test]
fn selected_b25_literal_key_child_value() {
    let input = super::source_numbers::input(
        "<r> <a k='x'><b>first</b><b>second</b></a><a k='x'><b>third</b></a><a k=''><b>empty</b></a><a><b>absent</b></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |value: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:key name="k" match="a" use="@k"/><xsl:template match="/"><xsl:value-of select="{value}"/></xsl:template></xsl:stylesheet>"#
                )
            };
            for (value, expected) in [
                ("key('k','x')/b", "first"),
                ("key('k','')/b", "empty"),
                ("key('k','missing')/b", ""),
            ] {
                let xml = sheet(value);
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "key",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for excluded in [
                "key('k',$v)/b",
                "key('k',@k)/b",
                if version == "1.0" {
                    "key('k','x')/b/c/d"
                } else {
                    "key('k','x')/b/c"
                },
                "key('k','x')/@*",
                "key('k','x')[last()]/b",
                "key('k','x')/*",
                "key('p:k','x')/b",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{excluded}"
                );
            }
        }
    }
}

#[test]
fn selected_b25_positioned_key_child_value() {
    let input = super::source_numbers::input(
        "<r> <a k='x'><b>A1</b><b>A2</b></a><a k='y'><b>wrong</b></a><a k='x'><b>B</b></a><a k='x'><b>C</b></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |value: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:key name="k" match="a" use="@k"/><xsl:template match="/"><xsl:value-of select="{value}"/></xsl:template></xsl:stylesheet>"#
                )
            };
            for (index, expected) in [(1, "A1"), (2, "B"), (3, "C"), (4, ""), (1024, "")] {
                let expression = format!("key('k','x')[{index}]/b");
                let compiled = selected(&[(PRINCIPAL, &sheet(&expression))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "position",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for index in [
                "0",
                "-1",
                "1.5",
                "$v",
                "last()",
                "position()=last()",
                "1025",
                "1][2",
            ] {
                let expression = format!("key('k','x')[{index}]/b");
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(&expression))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{expression}"
                );
            }
        }
    }
}

#[test]
fn selected_b25_last_key_value() {
    let input =
        super::source_numbers::input("<r> <a k='x'>A</a><a k='y'>Y</a><a k='x'>B<b>C</b>D</a></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |value: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:key name="k" match="a" use="@k"/><xsl:template match="/"><xsl:value-of select="{value}"/></xsl:template></xsl:stylesheet>"#
                )
            };
            for (key, expected) in [("x", "BCD"), ("y", "Y"), ("missing", "")] {
                let compiled =
                    selected(&[(PRINCIPAL, &sheet(&format!("key('k','{key}')[last()]")))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "last",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for excluded in [
                "key('k','x')[last()-1]",
                "key('k','x')[last()]/b",
                "key('k','x')[last()][1]",
                "key('k','x')[position()=last()]",
                "key('k',@k)[last()]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b25_position_equality_key_child_value() {
    let input = super::source_numbers::input(
        "<r> <a k='x'><b>A1</b><b>A2</b></a><a k='y'><b>wrong</b></a><a k='x'><b>B</b></a><a k='x'><b>C</b></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |value: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:key name="k" match="a" use="@k"/><xsl:template match="/"><xsl:value-of select="{value}"/></xsl:template></xsl:stylesheet>"#
                )
            };
            for (index, expected) in [(1, "A1"), (2, "B"), (3, "C"), (4, ""), (1024, "")] {
                let expression = format!("key('k','x')[position()={index}]/b");
                let compiled = selected(&[(PRINCIPAL, &sheet(&expression))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "position",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for index in [
                "0",
                "-1",
                "1.5",
                "$v",
                "last()",
                "position()=last()",
                "1025",
                "1][2",
                "1+0",
                "last()",
            ] {
                let expression = format!("key('k','x')[position()={index}]/b");
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(&expression))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{expression}"
                );
            }
        }
    }
}

#[test]
fn selected_b25_last_equality_key_value() {
    let input =
        super::source_numbers::input("<r> <a k='x'>A</a><a k='y'>Y</a><a k='x'>B<b>C</b>D</a></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |value: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:key name="k" match="a" use="@k"/><xsl:template match="/"><xsl:value-of select="{value}"/></xsl:template></xsl:stylesheet>"#
                )
            };
            for (key, expected) in [("x", "BCD"), ("y", "Y"), ("missing", "")] {
                let compiled = selected(&[(
                    PRINCIPAL,
                    &sheet(&format!("key('k','{key}')[last()=position()]")),
                )])
                .unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "last",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for excluded in [
                "key('k','x')[last()-1]",
                "key('k','x')[last()=position()]/b",
                "key('k','x')[last()=position()][1]",
                "key('k','x')[position()=last()]",
                "key('k',@k)[last()=position()]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b36_key_declaration_element_unions_index_once_in_document_order() {
    let compile = |pattern: &str| {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:key name="k" match="{pattern}" use="@k"/>
        <xsl:template match="/"><xsl:apply-templates select="key('k','x')"/></xsl:template>
        </xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &sheet)])
    };
    let source = super::source_numbers::input(
        "<r xmlns:p='urn:p'><b k='x'>B</b><p:a k='x'>wrong</p:a><a k='x'>A</a><c k='x'>C</c><a k='y'>wrong</a></r>",
    );
    for (pattern, expected) in [("a | b", "BA"), ("a|b|a", "BA"), ("a | c | b", "BAC")] {
        let program = compile(pattern).unwrap();
        measured_controls(
            &program,
            &source,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
        assert_eq!(
            execute(
                &program,
                &source,
                "uncached",
                &mut InvocationControl::unbounded().without_key_index_cache()
            )
            .unwrap(),
            expected
        );
    }
    let edge = format!("a|{}", "x".repeat(4094));
    assert!(compile(&edge).is_ok());
    for pattern in [
        "a|b|c|d",
        "a|@b",
        "a|b/c",
        "a|b[1]",
        "a|*",
        "a|p:b",
        "a||b",
        "a|&#xe9;",
        &format!("{edge}x"),
    ] {
        assert_eq!(
            compile(pattern).unwrap_err().category,
            FailureCategory::Unsupported,
            "{pattern}"
        );
    }
}

#[test]
fn selected_b25_child_key_declaration() {
    let input = super::source_numbers::input(
        "<r> <a><k>x</k><k>y</k><k>x</k><b>A</b></a><a><k>z<c>q</c></k><b>B</b></a><a><k/><b>empty</b></a><a><b>absent</b></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (key, expected) in [
                ("x", "A"),
                ("y", "A"),
                ("zq", "B"),
                ("", "empty"),
                ("missing", ""),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:key name="k" match="a" use="k"/><xsl:template match="/"><xsl:value-of select="key('k','{key}')/b"/></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "child-key",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "reference",
                        &mut InvocationControl::unbounded().without_key_index_cache()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
                let other = super::source_numbers::input("<r><a><k>x</k><b>other</b></a></r>");
                assert_eq!(
                    execute(
                        &compiled,
                        &other,
                        "other",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    if key == "x" { "other" } else { "" }
                );
                let pair = style
                    .replace("use=\"k\"", "use=\"k/c\"")
                    .replace("key('k','x')", "key('k','q')");
                let result = selected(&[(PRINCIPAL, &pair)]);
                if version == "1.0" {
                    assert_eq!(
                        execute(
                            &result.unwrap(),
                            &input,
                            "pair",
                            &mut InvocationControl::unbounded()
                        )
                        .unwrap(),
                        if key == "x" { "B" } else { "" }
                    );
                } else {
                    assert_eq!(result.unwrap_err().category, FailureCategory::Unsupported);
                }
                for excluded in [
                    "k/c/d",
                    "/r/k",
                    "*",
                    "p:k",
                    "k|@k",
                    "concat('x','y')",
                    "number(k/c)",
                    "$v",
                    "key('k','x')",
                ] {
                    assert_eq!(
                        selected(&[(
                            PRINCIPAL,
                            &style.replace("use=\"k\"", &format!("use=\"{excluded}\""))
                        )])
                        .unwrap_err()
                        .category,
                        FailureCategory::Unsupported,
                        "{excluded}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b25_literal_key_count() {
    let input = super::source_numbers::input(
        "<r> <a><k>x</k><k>x</k><a><k>x</k></a></a><a><k>y</k></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (key, expected) in [("x", "2"), ("y", "1"), ("missing", "0")] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:key name="k" match="a" use="k"/><xsl:template match="/"><xsl:value-of select="count(key('k','{key}'))"/></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                measured_controls(
                    &compiled,
                    &input,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "reference",
                        &mut InvocationControl::unbounded().without_key_index_cache()
                    )
                    .unwrap(),
                    expected
                );
                for excluded in [
                    "count(key('k','x')/k)",
                    "count(key('k','x')[1])",
                    "count(key('k',r/k))",
                    "count(key('k',key('k','x')))",
                    "count(key('p:k','x'))",
                ] {
                    let expr = format!("count(key('k','{key}'))");
                    assert_eq!(
                        selected(&[(PRINCIPAL, &style.replace(&expr, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported
                    );
                }
            }
        }
    }
}

fn literal_key_iteration_program(
    version: &str,
    strip: &str,
    select: &str,
    nested: bool,
) -> Result<StylesheetProgram, ExecutionFailure> {
    let body = format!(
        r#"<xsl:for-each select="{select}"><xsl:value-of select="position()"/><xsl:text>/</xsl:text><xsl:value-of select="last()"/><xsl:text>:</xsl:text><xsl:value-of select="b"/></xsl:for-each>"#
    );
    let body = if nested {
        format!(r#"<xsl:for-each select="r/empty">{body}</xsl:for-each>"#)
    } else {
        body
    };
    selected(&[(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:key name="k" match="a" use="@k"/><xsl:key name="k" match="a" use="@k"/><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
        ),
    )])
}

#[test]
fn selected_b26_literal_key_iteration() {
    let source = super::source_numbers::input(
        "<r> <a k='x'><b>A</b></a><a k='x,y'><b>comma</b></a><a k='x'><b>B</b></a><a k=''><b>empty</b></a><a><b>absent</b></a><empty/></r>",
    );
    let other = super::source_numbers::input("<r><a k='x'><b>C</b></a><empty/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for nested in [false, true] {
                for (expr, expected) in [
                    ("key('k','x')", "1/2:A2/2:B"),
                    ("key('k','x,y')", "1/1:comma"),
                    ("key('k','')", "1/1:empty"),
                    ("key('k','missing')", ""),
                ] {
                    let compiled =
                        literal_key_iteration_program(version, strip, expr, nested).unwrap();
                    assert_eq!(
                        execute(
                            &compiled,
                            &source,
                            "literal-key-iteration",
                            &mut InvocationControl::unbounded()
                        )
                        .unwrap(),
                        expected
                    );
                    let domains = if expected.is_empty() {
                        &[WorkDomain::XPathNodeVisit][..]
                    } else {
                        &[
                            WorkDomain::XPathNodeVisit,
                            WorkDomain::XdmStringValueNode,
                            WorkDomain::ResultNode,
                        ][..]
                    };
                    measured_controls(&compiled, &source, expected, domains);
                }
                let compiled =
                    literal_key_iteration_program(version, strip, "key('k','x')", nested).unwrap();
                for (input, expected) in [
                    (&source, "1/2:A2/2:B"),
                    (&other, "1/1:C"),
                    (&source, "1/2:A2/2:B"),
                ] {
                    assert_eq!(
                        execute(
                            &compiled,
                            input,
                            "source-isolation",
                            &mut InvocationControl::unbounded()
                        )
                        .unwrap(),
                        expected
                    );
                }
            }
            for expr in [
                "key('k',@k)",
                "key('k',$v)",
                "key('k',a/b)",
                "key($name,'x')",
                "key('p:k','x')",
                "key('k','x')[1]",
                "key('k','x')/b",
                "key('k','x')|a",
            ] {
                assert_eq!(
                    literal_key_iteration_program(version, strip, expr, false)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
            let compiled =
                literal_key_iteration_program(version, strip, "key('missing','x')", false).unwrap();
            let error = execute(
                &compiled,
                &source,
                "unknown-key",
                &mut InvocationControl::unbounded(),
            )
            .unwrap_err();
            assert!(
                error.contains("XTDE1260")
                    && error.contains("unknown-key")
                    && error.contains(PRINCIPAL),
                "{error}"
            );
        }
    }
}

#[test]
fn selected_position_key_walk_stops_before_publication_and_reuses_one_bucket() {
    let input = super::source_numbers::input(&format!(
        "<r> {}<a k='x'><b>end</b></a></r>",
        "<a k='x'><b>start</b></a> ".repeat(128)
    ));
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:strip-space elements="*"/>
        <xsl:output method="text"/>
        <xsl:key name="k" match="a" use="@k"/>
        <xsl:template match="/">
            <xsl:value-of select="key('k','x')[129]/b"/>
            <xsl:value-of select="key('k','x')[1]/b"/>
            <xsl:value-of select="key('k','x')[130]/b"/>
        </xsl:template>
    </xsl:stylesheet>"#;
    let compiled = selected(&[(PRINCIPAL, style)]).unwrap();
    for cached in [true, false] {
        let control = || {
            if cached {
                InvocationControl::unbounded()
            } else {
                InvocationControl::unbounded().without_key_index_cache()
            }
        };
        let mut cancelled = control().cancelling_on_charge(WorkDomain::XPathNodeVisit, 10);
        assert!(
            execute(&compiled, &input, "partial", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(cancelled.key_index_cache_observation(), (0, 0, 0));
        let mut clean = control();
        assert_eq!(
            execute(&compiled, &input, "reuse", &mut clean).unwrap(),
            "endstart"
        );
        let (builds, hits, _) = clean.key_index_cache_observation();
        assert_eq!((builds, hits), if cached { (1, 2) } else { (0, 0) });
    }
    measured_controls(&compiled, &input, "endstart", &[WorkDomain::XPathNodeVisit]);
}
fn positioned_key_dispatch(
    version: &str,
    expression: &str,
    extra_attributes: &str,
    children: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    let sheet = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="text"/><xsl:key name="k" match="a" use="@k"/>
        <xsl:template match="/"><xsl:apply-templates select="{expression}" {extra_attributes}>{children}</xsl:apply-templates>|<xsl:value-of select="position()"/></xsl:template>
        <xsl:template match="b"><xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
        </xsl:stylesheet>"#
    );
    selected(&[(PRINCIPAL, &sheet)])
}

#[test]
fn selected_positioned_key_child_dispatch_preserves_child_order_and_focus() {
    let input = super::source_numbers::input(
        "<r><a k='&#x732b;'><b>A</b></a><a k='x'><b>wrong</b></a><a k='&#x732b;'><b>B</b><b xmlns='urn:other'>wrong</b><b>C</b></a><a k='&#x732b;'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("key('k','&#x732b;')/b", "A:1/3;B:2/3;C:3/3;|1"),
            ("key('k','missing')/b", "|1"),
            ("key('k','&#x732b;')[1]/b", "A:1/1;|1"),
            ("key('k','&#x732b;')[2]/b", "B:1/2;C:2/2;|1"),
            ("key('k','&#x732b;')[3]/b", "|1"),
            ("key('k','&#x732b;')[1024]/b", "|1"),
            ("key('k','missing')[1]/b", "|1"),
        ] {
            let compiled = positioned_key_dispatch(version, expression, "", "").unwrap();
            measured_controls(
                &compiled,
                &input,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "uncached",
                    &mut InvocationControl::unbounded().without_key_index_cache()
                )
                .unwrap(),
                expected
            );
        }
    }
}

#[test]
fn selected_positioned_key_child_dispatch_keeps_bounds_and_adjacent_routes() {
    let empty = "key('k','')[1]/b";
    let padding = "x".repeat(4096 - empty.len() - 3);
    let edge = |suffix: &str| format!("key('k','{padding}&#x732b;{suffix}')[1]/b");
    assert!(positioned_key_dispatch("1.0", &edge(""), "", "").is_ok());
    for (expression, attributes, children) in [
        (edge("x").as_str(), "", ""),
        ("key('k','x')/b", "mode='m'", ""),
        ("key('k','x')/b", "", "<xsl:sort/>"),
        ("key('k','x')//b", "", ""),
        ("key('k','x')/b/c", "", ""),
        ("key('k','x')[0]/b", "", ""),
        ("key('k','x')[1025]/b", "", ""),
        ("key('k','x')[last()]/b", "", ""),
        ("key('k','x')[1][1]/b", "", ""),
        ("key('k','x')[1]/b/c", "", ""),
        ("key('k','x')[1]/@b", "", ""),
        ("key('k','x')[1]/*", "", ""),
        ("key('k','x')[1]/&#xe9;", "", ""),
        ("key('&#xe9;','x')[1]/b", "", ""),
        ("key('p:k','x')[1]/b", "", ""),
        ("key('k',@v)[1]/b", "", ""),
        ("key($name,'x')[1]/b", "", ""),
        ("key('k','x')[1]/b", "mode='m'", ""),
        ("key('k','x')[1]/b", "", "<xsl:sort/>"),
        (
            "key('k','x')[1]/b",
            "",
            "<xsl:with-param name='p' select='1'/>",
        ),
    ] {
        let error = positioned_key_dispatch("1.0", expression, attributes, children).unwrap_err();
        assert_eq!(
            error.category,
            FailureCategory::Unsupported,
            "{expression} {attributes} {children}"
        );
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

fn key_union_program(
    version: &str,
    expression: &str,
    attrs: &str,
    children: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    let sheet = format!(
        r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:key name="k" match="a" use="@k"/>
        <xsl:key name="j" match="a" use="@j"/>
        <xsl:template match="/"><xsl:apply-templates select="{expression}" {attrs}>{children}</xsl:apply-templates>|<xsl:value-of select="position()"/></xsl:template>
        <xsl:template match="a"><xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
        </xsl:stylesheet>"#
    );
    selected(&[(PRINCIPAL, &sheet)])
}

#[test]
fn selected_literal_key_union_merges_in_document_order() {
    let input = super::source_numbers::input(
        "<r><a k='x'>A</a><a j='y|z'>B</a><a k='x' j='y|z'>C</a><a k='other'>D</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (expr, expected) in [
            ("key('j','y|z')|key('k','x')", "A:1/3;B:2/3;C:3/3;|1"),
            ("key('k','x') | key('j','y|z')", "A:1/3;B:2/3;C:3/3;|1"),
            ("key('k','x')|key('k','x')", "A:1/2;C:2/2;|1"),
            ("key('k','missing')|key('j','missing')", "|1"),
        ] {
            let program = key_union_program(version, expr, "", "").unwrap();
            measured_controls(
                &program,
                &input,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert_eq!(
                execute(
                    &program,
                    &input,
                    "uncached",
                    &mut InvocationControl::unbounded().without_key_index_cache()
                )
                .unwrap(),
                expected
            );
        }
    }
}

#[test]
fn selected_literal_key_union_exclusions() {
    let pair = "key('k','x')|key('j','y')";
    for (expr, attrs, children) in [
        ("key('k','x')|key('j','y')|key('k','z')", "", ""),
        ("key('k','x')|key('j',@v)", "", ""),
        ("key('k','x')|key($j,'y')", "", ""),
        ("key('k','x')|key('j','y')[1]", "", ""),
        ("key('k','x')|document('other.xml')", "", ""),
        ("key('k','x')|a", "", ""),
        (pair, "mode='m'", ""),
        (pair, "", "<xsl:sort/>"),
        (pair, "", "<xsl:with-param name='x' select='1'/>"),
    ] {
        let error = key_union_program("1.0", expr, attrs, children).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{expr}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_child_key_union_combines_local_children_with_document_matches() {
    let input = super::source_numbers::input(
        "<r xmlns:p='urn:other'><a k='x'>A</a><g><a>B</a><p:a>skip</p:a><a k='x'>C</a></g><a>skip</a><a k='x'>D</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let compile = |expr: &str| {
            let sheet = format!(
                r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:other">
                <xsl:output method="text"/>
                <xsl:key name="k" match="a" use="@k"/>
                <xsl:template match="/"><xsl:apply-templates select="r/g"/></xsl:template>
                <xsl:template match="g"><xsl:apply-templates select="{expr}"/>|<xsl:value-of select="name()"/></xsl:template>
                <xsl:template match="a"><xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
                </xsl:stylesheet>"#
            );
            selected(&[(PRINCIPAL, &sheet)])
        };
        for (expr, expected) in [
            ("child::a|key('k','x')", "A:1/4;B:2/4;C:3/4;D:4/4;|g"),
            ("key('k','x') | child::a", "A:1/4;B:2/4;C:3/4;D:4/4;|g"),
            ("child::a|key('k','missing')", "B:1/2;C:2/2;|g"),
            ("child::missing|key('k','x')", "A:1/3;C:2/3;D:3/3;|g"),
        ] {
            let program = compile(expr).unwrap();
            measured_controls(
                &program,
                &input,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert_eq!(
                execute(
                    &program,
                    &input,
                    "uncached",
                    &mut InvocationControl::unbounded().without_key_index_cache()
                )
                .unwrap(),
                expected
            );
        }
        for path in [
            "child::*",
            "child::p:a",
            "child::a[1]",
            "child::a/b",
            "descendant::a",
            "child::&#xe9;",
            "child::a|child::b",
        ] {
            let error = compile(&format!("{path}|key('k','x')")).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{path}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_literal_key_dispatch_sorts_by_one_attribute_before_setting_focus() {
    let input = super::source_numbers::input(
        "<r xmlns:p='urn:p'><a k='x' rank='2'>A</a><a k='x' rank='10'>B</a><a k='y' rank='1'>skip</a><a k='x' rank='2'>C</a><a k='x' p:rank='3'>D</a><a k='x'>E</a></r>",
    );
    let key = "key('k','x')";
    let sort = "<xsl:sort select='@rank'/>";
    for version in ["1.0", "2.0", "3.0"] {
        for (body, expected) in [
            ("", "A:1/5;B:2/5;C:3/5;D:4/5;E:5/5;|1"),
            (sort, "D:1/5;E:2/5;B:3/5;A:4/5;C:5/5;|1"),
            (
                "<xsl:sort select='@rank' order='descending' data-type='text'/>",
                "A:1/5;C:2/5;B:3/5;D:4/5;E:5/5;|1",
            ),
        ] {
            let program = key_union_program(version, key, "", body).unwrap();
            measured_controls(
                &program,
                &input,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::ResultNode,
                ],
            );
            assert_eq!(
                execute(
                    &program,
                    &input,
                    "uncached",
                    &mut InvocationControl::unbounded().without_key_index_cache()
                )
                .unwrap(),
                expected
            );
        }
        for (select, attrs, body) in [
            (key, "mode='m'", ""),
            (key, "mode='m'", sort),
            (key, "", "<xsl:sort select='@rank'/><xsl:sort/>"),
            (
                key,
                "",
                "<xsl:sort select='@rank'/><xsl:with-param name='p' select='1'/>",
            ),
            (key, "", "<xsl:sort select='@rank' data-type='number'/>"),
            (key, "", "<xsl:sort select='@rank' lang='en'/>"),
            (key, "", "<xsl:sort select='@rank' order='{$v}'/>"),
            (key, "", "<xsl:sort select='b/@rank'/>"),
            ("key('k','x')|key('k','y')", "", sort),
        ] {
            let error = key_union_program(version, select, attrs, body).unwrap_err();
            assert_eq!(
                error.category,
                FailureCategory::Unsupported,
                "{select} {body}"
            );
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

fn check_key_iteration(program: &StylesheetProgram, input: &Document, expected: &str) {
    measured_controls(
        program,
        input,
        expected,
        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
    );
    assert_eq!(
        execute(
            program,
            input,
            "uncached",
            &mut InvocationControl::unbounded().without_key_index_cache()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn selected_key_descendant_iteration_is_relative_ordered_and_duplicate_free() {
    let input = super::source_numbers::input(
        "<r xmlns:p='urn:other'><hit><b>outside</b></hit><a k='x//y'><hit><b>A</b></hit><a k='x//y'><deep><hit><b>B</b></hit></deep></a><p:hit><b>skip</b></p:hit></a><a k='z'><hit><b>wrong</b></hit></a><a k='x//y'><hit><b>C</b></hit></a><empty/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let path = "key('k', 'x//y')//hit";
        let program = literal_key_iteration_program(version, "", path, true).unwrap();
        check_key_iteration(&program, &input, "1/3:A2/3:B3/3:C");
        let empty =
            literal_key_iteration_program(version, "", "key('k','absent')//hit", false).unwrap();
        assert_eq!(
            execute(
                &empty,
                &input,
                "missing",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            ""
        );
        for expression in [
            "key('k',@id)//hit",
            "key('k','x')//*",
            "key('k','x')//p:hit",
            "key('k','x')//hit[1]",
            "key('k','x')//hit/b",
            "key('k','x')//hit//b",
            "key('k','x')//&#xe9;",
        ] {
            let error = literal_key_iteration_program(version, "", expression, false).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn iteration_key_values_follow_each_context_and_merge_document_matches() {
    let input = super::source_numbers::input(
        "<r xmlns:p='urn:p'><a k='x'><b>A</b></a><a k='y'><b>B</b></a><a k='x'><b>C</b></a><a k='z'><b>D</b></a><empty><v>z</v><g><v>y</v><v>y</v><more><v><part>x</part></v></more><p:v>z</p:v></g></empty><empty><g><v>z</v></g></empty><empty/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let program = literal_key_iteration_program(version, "", "key('k', *//v)", true).unwrap();
        check_key_iteration(&program, &input, "1/3:A2/3:B3/3:C1/1:D");
        for expression in [
            "key('k',//v)",
            "key('k',*//p:v)",
            "key('k',*//*)",
            "key('k',*//v[1])",
            "key('k',*//v)/b",
            "key('k',*//v)//b",
            "key($k,*//v)",
            "key('p:k',*//v)",
            "key('k',*//v | *//w)",
            "key('k',*//v,'extra')",
        ] {
            let error = literal_key_iteration_program(version, "", expression, true).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn iteration_nested_lookup_uses_all_inner_child_values_once() {
    let input = super::source_numbers::input(
        "<r xmlns:p='urn:other'><a k='x'><b>A</b></a><a k='y'><b>B</b></a><a k='z'><b>skip</b></a><a k='a/b'><v>y</v><v>y</v><p:v>z</p:v></a><a k='a/b'><v><c>x</c></v><deep><v>z</v></deep></a><empty/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let program =
            literal_key_iteration_program(version, "", "key('k',key('k', 'a/b')/v)", true).unwrap();
        check_key_iteration(&program, &input, "1/2:A2/2:B");
        let missing =
            literal_key_iteration_program(version, "", "key('k',key('k','missing')/v)", false)
                .unwrap();
        assert_eq!(
            execute(
                &missing,
                &input,
                "missing",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            ""
        );
        for expr in [
            "key('k',key('k','x'))",
            "key('k',key('k',@v)/v)",
            "key('k',key('k','x')/p:v)",
            "key('k',key('k','x')//v)",
            "key('k',key('k','x')/v/b)",
            "key('k',key('k','x')[1]/v)",
            "key('k',key('k','x')/v[1])",
            "key('k',key('k',key('k','x')/v)/v)",
            "key('k',key('k','x')/v)//b",
        ] {
            let error = literal_key_iteration_program(version, "", expr, false).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expr}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_direct_text_key_indexes_each_visible_child_once_per_parent() {
    let input = super::source_numbers::input(
        "<r><a>x<b>nested</b>x</a><a>x<b>second</b></a><a>y<![CDATA[z]]><b>third</b></a><a> <b>space</b></a></r>",
    );
    for (strip, spaces) in [("", "1"), (r#"<xsl:strip-space elements="*"/>"#, "0")] {
        let sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
            {strip}<xsl:output method="text"/><xsl:key name="k" match="a" use="text()"/>
            <xsl:template match="/"><xsl:value-of select="count(key('k','x'))"/>|<xsl:value-of select="key('k','x')/b"/>|<xsl:value-of select="count(key('k','nested'))"/>|<xsl:value-of select="key('k','yz')/b"/>|<xsl:value-of select="count(key('k',' '))"/></xsl:template>
        </xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let expected = format!("2|nested|0|third|{spaces}");
        measured_controls(
            &compiled,
            &input,
            &expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
        assert_eq!(
            execute(
                &compiled,
                &input,
                "uncached",
                &mut InvocationControl::unbounded().without_key_index_cache()
            )
            .unwrap(),
            expected
        );
        for excluded in [
            sheet.replace("text()", ".//text()"),
            sheet.replace("text()", "text()[1]"),
            sheet.replace("match=\"a\"", "match=\"a|b\""),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_literal_key_attribute_uses_first_present_in_document_order() {
    let source = super::source_numbers::input(
        "<r><a k='x'/><a k='x' title='first'/><a k='x' title='later'/><a k='y'/></r>",
    );
    let sheet = |expr: &str| {
        format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/><xsl:key name="k" match="a" use="@k"/>
        <xsl:template match="/"><xsl:value-of select="{expr}"/>|<xsl:value-of select="key('k','y')/@title"/>|<xsl:value-of select="key('k','missing')/@title"/></xsl:template>
    </xsl:stylesheet>"#
        )
    };
    let compiled = selected(&[(PRINCIPAL, &sheet("key('k','x')/@title"))]).unwrap();
    measured_controls(
        &compiled,
        &source,
        "first||",
        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
    );
    assert_eq!(
        execute(
            &compiled,
            &source,
            "uncached",
            &mut InvocationControl::unbounded().without_key_index_cache()
        )
        .unwrap(),
        "first||"
    );
    for excluded in [
        "key('k','x')/@p:title",
        "key('k','x')[1]/@title",
        "key('k','x')/a/@title",
        "key('k',@k)/@title",
        "key('k','x')/@title/b",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(excluded))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_key_names_resolve_each_static_binding_independently() {
    let source =
        super::source_numbers::input("<r><a><v>x</v><b>A</b></a><c><v>x</v><b>C</b></c></r>");
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:a" xmlns:q="urn:a" version="1.0">
        <xsl:output method="text"/>
        <xsl:key name="p:k" match="a" use="v"/>
        <xsl:key name="p:k" xmlns:p="urn:c" match="c" use="v"/>
        <xsl:template match="/"><xsl:value-of select="key('q:k','x')/b"/>|<xsl:value-of xmlns:q="urn:c" select="key('q:k','x')/b"/>|<xsl:value-of select="key('p:k','x')/b"/></xsl:template>
    </xsl:stylesheet>"#;
    let compiled = selected(&[(PRINCIPAL, sheet)]).unwrap();
    measured_controls(
        &compiled,
        &source,
        "A|C|A",
        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
    );
    assert_eq!(
        execute(
            &compiled,
            &source,
            "uncached",
            &mut InvocationControl::unbounded().without_key_index_cache()
        )
        .unwrap(),
        "A|C|A"
    );
    for excluded in [
        sheet.replace("p:k", "missing:k"),
        sheet.replace("q:k", "missing:k"),
        sheet.replace("q:k", "q:a:b"),
        sheet.replace("use=\"v\"", "use=\"@v\""),
        sheet.replace("key('q:k','x')/b", "count(key('q:k','x'))"),
        sheet.replace("key('q:k','x')/b", "key('q:k','x')[1]/b"),
        sheet.replace("key('q:k','x')/b", "key('q:k','x')/@b"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_scalar_keys_convert_first_child_and_fold_numeric_lookups() {
    let source = super::source_numbers::input(
        "<r><a><q>01.00</q><q>3</q><b>first</b></a><a><q>3.70</q><b>decimal</b></a><a><q>2</q><b>sum</b></a><a/><a><q>bad</q></a></r>",
    );
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="text"/>
      <xsl:key name="all" match="a" use="'x'"/>
      <xsl:key name="k" match="a" use="number(q)"/>
      <xsl:template match="/"><xsl:value-of select="key('all','x')/b"/>|<xsl:value-of select="key('k',1.0)/b"/>|<xsl:value-of select="key('k',3.7)/b"/>|<xsl:value-of select="key('k',1 + 1)/b"/>|<xsl:value-of select="key('k',3)/b"/>|<xsl:value-of select="count(key('k','NaN'))"/></xsl:template>
    </xsl:stylesheet>"#;
    let program = selected(&[(PRINCIPAL, sheet)]).unwrap();
    let expected = "first|first|decimal|sum||2";
    measured_controls(
        &program,
        &source,
        expected,
        &[
            WorkDomain::XPathOperation,
            WorkDomain::XPathNodeVisit,
            WorkDomain::ResultNode,
        ],
    );
    assert_eq!(
        execute(
            &program,
            &source,
            "uncached",
            &mut InvocationControl::unbounded().without_key_index_cache()
        )
        .unwrap(),
        expected
    );
    for value in [
        "1e0",
        "-1",
        "1 + @v",
        "1.0 + 1",
        "1+1+1",
        "1*1",
        "1234567890123456",
    ] {
        let refused = sheet.replace("key('k',1.0)/b", &format!("key('k',{value})/b"));
        assert_eq!(
            selected(&[(PRINCIPAL, &refused)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{value}"
        );
    }
    for refused in [
        sheet.replace("number(q)", "number(q/b)"),
        sheet.replace("number(q)", "number(@v)"),
        sheet.replace("key('k',3)/b", "key('k',3)[1]/b"),
        sheet.replace("key('k',3)/b", "count(key('k',3))"),
        sheet.replace("key('k',3)/b", "key('k',3)/@b"),
        sheet
            .replace("key('k',3)/b", "key('p:k',3)/b")
            .replace("<xsl:stylesheet ", "<xsl:stylesheet xmlns:p='urn:other' "),
        sheet.replace("match=\"a\"", "match=\"a|b\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &refused)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_literal_key_copy_preserves_subtrees_and_document_order() {
    let source = super::source_numbers::input(
        "<r><a k='x'><p:n xmlns:p='urn:p'>first</p:n></a><a k='y'>skip</a><g><a k='x'>second</a></g></r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="xml" omit-xml-declaration="yes"/>
    <xsl:key name="k" match="a" use="@k"/>
    <xsl:template match="/"><out><xsl:copy-of select="key('k','x')"/></out></xsl:template>
    </xsl:stylesheet>"#;
    let expected = r#"<out><a k="x"><p:n xmlns:p="urn:p">first</p:n></a><a k="x">second</a></out>"#;
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        measured_controls(
            &program,
            &source,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
        let missing = compiler_program(&sheet.replace("'x'", "'absent'"), profile);
        assert_eq!(
            execute(
                &missing,
                &source,
                "empty",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "<out></out>"
        );
        let unknown = compiler_program(&sheet.replace("'k'", "'missing'"), profile);
        let error = execute(
            &unknown,
            &source,
            "missing-key",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(
            error.contains("XTDE1260")
                && error.contains("missing-key")
                && error.contains(PRINCIPAL),
            "{error}"
        );
    }
    for lookup in [
        "key('k',$value)",
        "key('k',@k)",
        "key('k','x')/a",
        "key('k','x')[1]",
    ] {
        let other = sheet.replace("key('k','x')", lookup);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{lookup}"
        );
    }
}

#[path = "source_key_tests/local_iteration.rs"]
mod local_iteration;

#[path = "source_key_tests/child_paths.rs"]
mod child_paths;
