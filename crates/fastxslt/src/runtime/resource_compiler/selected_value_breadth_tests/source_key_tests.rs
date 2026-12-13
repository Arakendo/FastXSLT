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
                "key('k','x')/b/c",
                "key('k','x')/@k",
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
                for excluded in [
                    "k/c",
                    "/r/k",
                    "*",
                    "p:k",
                    "k|@k",
                    "'x'",
                    "number(k)",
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
