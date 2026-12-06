//! Bounded source count admission through the existing shared path evaluator.
use super::*;

fn count_program(
    version: &str,
    strip: &str,
    expression: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    selected(&[(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        ),
    )])
}

#[test]
fn selected_b26_named_child_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <div/><p:div/><div><div/></div><a-b/><empty/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expr, expected) in [
                ("count(div)", "2"),
                ("count( a-b )", "1"),
                ("count(missing)", "0"),
                ("count(r)", "0"),
            ] {
                let compiled = count_program(version, strip, expr).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
            }
            for expr in [
                "count(r/div)",
                "count(//div/b)",
                "count(/r[1])",
                "count(p:div)",
                "count(div[1])",
                "count($v)",
                "count(@v)",
                "count(div)+1",
            ] {
                assert_eq!(
                    count_program(version, strip, expr).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
        let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="count(r)"/><xsl:for-each select="r/div"><xsl:value-of select="count(div)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &source,
                "changing-count-focus",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "101"
        );
    }
}

#[test]
fn selected_b26_terminal_text_comment_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><a>one<b/>two<!--c--><?pi x?></a><a> </a><p:a>hidden<!--p--></p:a><group><a>A<!--g-->B</a></group></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expr, expected) in [
                ("count(a/text())", if strip.is_empty() { "3" } else { "2" }),
                ("count(a/comment())", "1"),
                ("count(group/a/text())", "2"),
                ("count(group/a/comment())", "1"),
                ("count(missing/text())", "0"),
                ("count(missing/comment())", "0"),
            ] {
                let compiled = count_program(version, strip, expr).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                // Counting nodes must not need their string values.
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes: 0,
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "count-without-atomization",
                        &mut control
                    )
                    .unwrap(),
                    expected
                );
                assert_eq!(control.consumed(WorkDomain::XdmStringValueNode), 0);
            }
            for expr in [
                "count(/r/a/text())",
                "count(//a/text())",
                "count(a/*/text())",
                "count(p:a/text())",
                "count(a[1]/text())",
                "count(a/text()[1])",
                "count($v/text())",
                "count(a/processing-instruction())",
                "count(a/node())",
                "count(a/text())+1",
            ] {
                assert_eq!(
                    count_program(version, strip, expr).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}

#[test]
fn selected_b26_root_descendant_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a/><p:a/><nest><a/><empty/></nest></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expr, expected) in [
                ("count(//*)", "6"),
                ("count(//a)", "2"),
                ("count(//r)", "1"),
                ("count(//missing)", "0"),
            ] {
                for context in ["r", "r/nest"] {
                    let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{context}"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &source,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                    let mut control = InvocationControl::new(
                        CancellationToken::new(),
                        WorkLimits {
                            xdm_string_value_nodes: 0,
                            ..WorkLimits::unbounded()
                        },
                    );
                    assert_eq!(
                        execute(&compiled, &source, "root-count", &mut control).unwrap(),
                        expected
                    );
                }
            }
            for expr in [
                "count(//p:a)",
                "count(//a[1])",
                "count(//a/b)",
                "count(//text())",
                "count(//comment())",
                "count(.//a)",
                "count(/descendant::*)",
                "count(//*)+1",
            ] {
                assert_eq!(
                    count_program(version, strip, expr).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}

#[test]
fn selected_b26_attribute_presence_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><a x=''/><a x='0'/><a/><a p:x='wrong'/><p:a x='wrong'/><g><a x='nested'/></g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("count(a[@x])", "2"),
                ("count( a[@x] )", "2"),
                ("count(a[@missing])", "0"),
                ("count(missing[@x])", "0"),
            ] {
                let compiled = count_program(version, strip, expression).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes: 0,
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    execute(&compiled, &source, "count-no-atomization", &mut control).unwrap(),
                    expected
                );
                assert_eq!(control.consumed(WorkDomain::XdmStringValueNode), 0);
            }
            for expression in [
                "count(a[@x and @y])",
                "count(a[@p:x])",
                "count(p:a[@x])",
                "count(*[@x])",
                "count(a[@*])",
                "count(a/b[@x])",
                "count(a[@x])+1",
            ] {
                assert_eq!(
                    count_program(version, strip, expression)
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
fn selected_b26_attribute_equality_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a x=''/><a x='value'/><a/><a p:x='value'/><p:a x='value'/><g><a x='value'/></g> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expr, expected) in [
                ("count(a[@x=''])", "1"),
                ("count( a[@x='value'] )", "1"),
                ("count(a[@x='absent'])", "0"),
                ("count(a[@missing=''])", "0"),
                ("count(missing[@x=''])", "0"),
            ] {
                let compiled = count_program(version, strip, expr).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                // Attribute payload comparison need not construct element string values.
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes: 0,
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    execute(&compiled, &source, "count", &mut control).unwrap(),
                    expected
                );
                assert_eq!(control.consumed(WorkDomain::XdmStringValueNode), 0);
                for at in [0, 2] {
                    assert!(
                        execute(
                            &compiled,
                            &source,
                            "cancel",
                            &mut InvocationControl::unbounded()
                                .cancelling_on_charge(WorkDomain::XPathNodeVisit, at)
                        )
                        .unwrap_err()
                        .contains("FXCT0001")
                    );
                }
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
            for excluded in [
                "count(*[@x=''])",
                "count(p:a[@x=''])",
                "count(a[@p:x=''])",
                "count(a[@x='']/b)",
            ] {
                assert_eq!(
                    count_program(version, strip, excluded)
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
fn selected_b26_attribute_length_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a x=''/><a x='é😀'/><a x='x'/><a/><a p:x='wrong'/><p:a x=''/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("count(a[string-length(@x)=0])", "3"),
                ("count(a[0=string-length(@x)])", "3"),
                ("count( a[string-length(@x) = 2] )", "1"),
                ("count(a[1=string-length(@x)])", "1"),
                ("count(a[string-length(@missing)=0])", "5"),
                ("count(a[string-length(@x)=1024])", "0"),
                ("count(missing[string-length(@x)=0])", "0"),
            ] {
                let compiled = count_program(version, strip, expression).unwrap();
                let domains = if expression.starts_with("count(missing") {
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode][..]
                } else {
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XPathOperation,
                        WorkDomain::ResultNode,
                    ][..]
                };
                super::super::source_arithmetic::measured_controls(
                    &compiled, &source, expected, domains,
                );
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes: 0,
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    execute(&compiled, &source, "length", &mut control).unwrap(),
                    expected
                );
                assert_eq!(control.consumed(WorkDomain::XdmStringValueNode), 0);
            }
            for excluded in [
                "count(a[string-length(@x)!=0])",
                "count(a[string-length(@x)=-1])",
                "count(a[string-length(@x)=1.5])",
                "count(a[string-length(@x)=1025])",
                "count(a[string-length(@x)=$v])",
                "count(a[string-length(@p:x)=0])",
                "count(*[string-length(@x)=0])",
            ] {
                assert_eq!(
                    count_program(version, strip, excluded)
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
fn selected_b26_attribute_inequality_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a x=''/><a x='é😀'/><a x='x'/><a/><a p:x='wrong'/><p:a x='wrong'/><g><a x='nested'/></g> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("count(a[@x!=''])", "2"),
                ("count( a[@x!='é😀'] )", "2"),
                ("count(a[@x!='absent'])", "3"),
                ("count(a[@missing!=''])", "0"),
                ("count(missing[@x!=''])", "0"),
            ] {
                let compiled = count_program(version, strip, expression).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes: 0,
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    execute(&compiled, &source, "inequality", &mut control).unwrap(),
                    expected
                );
                assert_eq!(control.consumed(WorkDomain::XdmStringValueNode), 0);
                for at in [0, 2] {
                    assert!(
                        execute(
                            &compiled,
                            &source,
                            "cancel",
                            &mut InvocationControl::unbounded()
                                .cancelling_on_charge(WorkDomain::XPathNodeVisit, at)
                        )
                        .unwrap_err()
                        .contains("FXCT0001")
                    );
                }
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
            for excluded in [
                "count(a[''!=@x])",
                "count(a[@x!='' and @y])",
                "count(*[@x!=''])",
                "count(p:a[@x!=''])",
                "count(a[@p:x!=''])",
                "count(a[@x!='']/b)",
            ] {
                assert_eq!(
                    count_program(version, strip, excluded)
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
fn selected_b26_attribute_length_relation_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a x=''/><a x='é😀'/><a x='x'/><a/><a p:x='wrong'/><p:a x='wrong'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("count(a[string-length(@x)>0])", "2"),
                ("count( a[string-length(@x) > 1] )", "1"),
                ("count(a[string-length(@x)>2])", "0"),
                ("count(a[string-length(@missing)>0])", "0"),
                ("count(a[string-length(@x)>1024])", "0"),
            ] {
                let compiled = count_program(version, strip, expression).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XPathOperation,
                        WorkDomain::ResultNode,
                    ],
                );
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes: 0,
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    execute(&compiled, &source, "length", &mut control).unwrap(),
                    expected
                );
                for at in [0, 2] {
                    assert!(
                        execute(
                            &compiled,
                            &source,
                            "cancel",
                            &mut InvocationControl::unbounded()
                                .cancelling_on_charge(WorkDomain::XPathOperation, at)
                        )
                        .unwrap_err()
                        .contains("FXCT0001")
                    );
                }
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
            for excluded in [
                "count(a[0&lt;string-length(@x)])",
                "count(a[string-length(@x)>=0])",
                "count(a[string-length(@x)&lt;2])",
                "count(a[string-length(@x)>-1])",
                "count(a[string-length(@x)>1.5])",
                "count(a[string-length(@x)>1025])",
                "count(a[string-length(@x)>$v])",
                "count(a[not(string-length(@x)>0)])",
            ] {
                assert_eq!(
                    count_program(version, strip, excluded)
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
fn selected_b26_negated_attribute_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a x=''/><a x='é😀'/><a x='x'/><a/><a p:x='wrong'/><p:a x='wrong'/><g><a/></g> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("count(a[not(@x)])", "2"),
                ("count(a[not(@missing)])", "5"),
                ("count(a[not(@x='')])", "4"),
                ("count(a[@x!=''])", "2"),
                ("count(a[not(@x='é😀')])", "4"),
                ("count(a[not(@missing='')])", "5"),
                ("count(a[not(string-length(@x)=0)])", "2"),
                ("count(a[not(2=string-length(@x))])", "4"),
                ("count(a[not(string-length(@missing)=0)])", "0"),
                ("count(missing[not(@x)])", "0"),
            ] {
                let compiled = count_program(version, strip, expression).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes: 0,
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    execute(&compiled, &source, "not", &mut control).unwrap(),
                    expected
                );
                for at in [0, 2] {
                    assert!(
                        execute(
                            &compiled,
                            &source,
                            "cancel",
                            &mut InvocationControl::unbounded()
                                .cancelling_on_charge(WorkDomain::XPathNodeVisit, at)
                        )
                        .unwrap_err()
                        .contains("FXCT0001")
                    );
                }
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
            for excluded in [
                "count(a[not(not(@x))])",
                "count(a[not(@x!='')])",
                "count(a[not(@x and @y)])",
                "count(a[not(@p:x)])",
                "count(*[not(@x)])",
                "count(a[not(string-length(@x)>0)])",
                "count(a[not(string-length(@x)=1025)])",
                "count(a[not(@x)]/b)",
            ] {
                assert_eq!(
                    count_program(version, strip, excluded)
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
fn selected_absolute_named_child_count_keeps_document_origin() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:other'> <a> <b/><b/><p:b/><nest><b/></nest></a><p:a><b/></p:a><a><b/></a><scope><r><a><b/></a></r></scope><scope/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", "<xsl:strip-space elements='*'/>"] {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="count(/r)"/>|<xsl:for-each select="r/scope"><xsl:value-of select="position()"/>:<xsl:value-of select="count(/r/a/b)"/>/<xsl:value-of select="count(/r/missing/b)"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            let expected = "1|1:3/0;2:3/0;";
            super::super::source_arithmetic::measured_controls(
                &program,
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            let mut cancel =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 3);
            assert!(
                execute(&program, &source, "count-cancel", &mut cancel)
                    .unwrap_err()
                    .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &program,
                    &source,
                    "count-reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
}

#[test]
fn selected_absolute_named_child_count_lexical_and_step_limits() {
    let source = super::super::source_numbers::input(
        "<r><a><b><c><d><e><f><g/></f></e></d></c></b></a></r>",
    );
    let exact = format!("count(/{})", "v".repeat(4096 - "count(/)".len()));
    let overlong = exact.replacen("/v", "/vv", 1);
    for (expression, expected) in [("count(/r/a/b/c/d/e/f/g)", "1"), (exact.as_str(), "0")] {
        let compiled = count_program("1.0", "", expression).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &source,
                "count-boundary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    for expression in [
        overlong.as_str(),
        "count(/r/a/b/c/d/e/f/g/h)",
        "count(r/a/b)",
        "count(/r/a/@v)",
        "count(/r/a/*)",
        "count(/r/p:a/b)",
        "count(/r/é/b)",
        "count(/r/a[1]/b)",
        "count(/r/child::a/b)",
    ] {
        let err = count_program("1.0", "", expression).unwrap_err();
        assert_eq!(err.category, FailureCategory::Unsupported, "{expression}");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}
