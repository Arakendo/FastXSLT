use super::*;

#[test]
fn selected_b28_zero_argument_string_value() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:value-of select="string()"/>;<xsl:for-each select="r"><xsl:value-of select="string()"/>;<xsl:for-each select="node()"><xsl:value-of select="string()"/>|</xsl:for-each>;<xsl:value-of select="string()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
                ("<r/>", "!;;;"),
                (
                    "<r>t<a>A<b>B</b></a><!--C--><?p D?></r>",
                    "!tAB;tAB;t|AB|C|D|;tAB",
                ),
                (
                    "<r> <a>A</a> </r>",
                    if strip.is_empty() {
                        "! A ; A ; |A| |; A "
                    } else {
                        "!A;A;A|;A"
                    },
                ),
            ] {
                let source = super::super::source_numbers::input(xml);
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
                    )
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
            for expression in [
                "string()/@name",
                "count(string())",
                "string(string())",
                "string(., .)",
            ] {
                let excluded = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
                );
                assert_eq!(
                    selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expression}"
                );
            }
        }
    }
}

#[test]
fn selected_b28_first_text_string_length() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:for-each select="r"><xsl:value-of select="string-length(string(text()))"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
                ("<r>雪😀x<!--split-->longer<a>descendant</a></r>", "!3"),
                ("<r><a>descendant</a></r>", "!0"),
                (
                    "<r> <!--split-->abc</r>",
                    if strip.is_empty() { "!1" } else { "!3" },
                ),
                ("<r>e&#x301;<?p d?>ignored</r>", "!2"),
            ] {
                let source = super::super::source_numbers::input(xml);
                let domains = if expected == "!0" {
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode][..]
                } else {
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ][..]
                };
                super::super::source_arithmetic::measured_controls(
                    &compiled, &source, expected, domains,
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                    )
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
        }
        for expression in [
            "string-length(string(node()))",
            "string-length(string(text()[1]))",
            "string-length(string(.))",
            "string-length(string(text()), 1)",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b28_first_descendant_string() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:for-each select="r"><xsl:value-of select="string(a//*)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
                (
                    "<r><a>excluded<b>雪<c>😀</c>x</b><d>later</d></a><a><b>last</b></a></r>",
                    "!雪😀x",
                ),
                ("<r><a><b/><c>later</c></a></r>", "!"),
                ("<r><a>text only</a></r>", "!"),
                (
                    "<r xmlns:p='urn:p'><p:a><b>wrong</b></p:a><a><p:b>right</p:b></a></r>",
                    "!right",
                ),
                (
                    "<r><a><b> <c>text</c> </b></a></r>",
                    if strip.is_empty() { "! text " } else { "!text" },
                ),
            ] {
                let source = super::super::source_numbers::input(xml);
                let domains = if xml.contains("text only") {
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode][..]
                } else {
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ][..]
                };
                super::super::source_arithmetic::measured_controls(
                    &compiled, &source, expected, domains,
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                    )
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
        }
        for expression in [
            "string(p:a//*)",
            "string(*//*)",
            "string(/a//*)",
            "string(a/b//*)",
            "string(a//*[1])",
            "string(a//*/@name)",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b28_comment_iteration_lexical_whitespace() {
    for version in ["1.0", "2.0", "3.0"] {
        for whitespace in ["", " ", "&#x9;", "&#xA;", "&#xD;", " &#x9;&#xA;&#xD; "] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">!<xsl:for-each select="r"><xsl:for-each select="comment{whitespace}()"><xsl:value-of select="position()"/>:<xsl:value-of select="."/>|</xsl:for-each>;<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let source = super::super::source_numbers::input(
                "<r>text<!--雪😀--><a><!--nested--></a><!----><?p d?><!--last--></r>",
            );
            let expected = "!1:雪😀|2:|3:last|;r";
            super::super::source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XdmStringValueNode,
                    WorkDomain::ResultNode,
                ],
            );
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                )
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
        for selection in [
            "comment ( )",
            "comment (1)",
            "p:comment ()",
            "comment ()[1]",
            "comment ()/..",
            "text ()",
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:template match="/"><xsl:for-each select="{selection}"><xsl:value-of select="."/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            assert_eq!(
                selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b29_contains_bounded_concatenations() {
    let input = super::super::source_numbers::input("<r>A<b>雪</b>😀,</r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("contains(concat(.,'BC'),concat('雪','😀,B'))", "true"),
                ("contains(concat(.,''),concat('',''))", "true"),
                ("contains(concat(.,'Z'),concat('Z','missing'))", "false"),
                (
                    "contains(concat(.,'12345678'),concat('1','2','3','4','5','6','7','8'))",
                    "true",
                ),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &input,
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ],
                );
                assert!(
                    execute(
                        &compiled,
                        &input,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
                    )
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
        for expression in [
            "contains(concat('x',.),concat('a','b'))",
            "contains(concat(.,'x'),concat('a',.))",
            "contains(concat(.,'x'),concat('1','2','3','4','5','6','7','8','9'))",
            "starts-with(concat(.,'x'),concat('a','b'))",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b29_root_filtered_concat() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for expression in ["concat(/*, /*[@id='x'])", "concat(/*[@id='x'], /*)"] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/b"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                for (source, expected) in [
                    ("<r id='x'>A<b>雪</b></r>", "A雪A雪"),
                    ("<r id='y'>A<b>雪</b></r>", "A雪"),
                    ("<r id=''>A<b>雪</b></r>", "A雪"),
                    ("<r>A<b>雪</b></r>", "A雪"),
                    ("<r xmlns:p='urn:p' p:id='x'>A<b>雪</b></r>", "A雪"),
                    (
                        "<r id='x'> <b>雪</b> </r>",
                        if strip.is_empty() {
                            " 雪  雪 "
                        } else {
                            "雪雪"
                        },
                    ),
                ] {
                    let input = super::super::source_numbers::input(source);
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[
                            WorkDomain::XPathNodeVisit,
                            WorkDomain::XdmStringValueNode,
                            WorkDomain::ResultNode,
                        ],
                    );
                    assert!(
                        execute(
                            &compiled,
                            &input,
                            "cancel",
                            &mut InvocationControl::unbounded()
                                .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
                        )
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
        }
        for expression in [
            "concat(/*, /*[@p:id='x'])",
            "concat(/*, /*[@*='x'])",
            "concat(/*, /*[@id=1])",
            "concat(/*, /*[@id='x'][1])",
            "concat(/*, /*[@id='x'], 'extra')",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b31_root_descendant_value() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><p:v>wrong</p:v><v>A<b>B</b></v><n><v>later</v></n><n/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="//v"/>;<xsl:for-each select="r/n"><xsl:value-of select="//v"/>:<xsl:value-of select="//missing"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        super::super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            "AB;AB:;AB:;",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XdmStringValueNode,
                WorkDomain::ResultNode,
            ],
        );
        assert!(
            execute(
                &compiled,
                &source,
                "cancel",
                &mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        let nested = super::super::source_numbers::input(
            "<r xmlns:p='urn:p'><p:v><b>wrong parent</b></p:v><v><p:b>wrong child</p:b><v><b>first<n>!</n></b></v><b>later</b></v><n/></r>",
        );
        let nested_style = style
            .replace("//v", "//v/b")
            .replace("//missing", "//v/missing");
        super::super::source_arithmetic::measured_controls(
            &selected(&[(PRINCIPAL, &nested_style)]).unwrap(),
            &nested,
            "first!;first!:;",
            &[WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode],
        );
        for key in [".//v", "//p:v", "//v/b/c"] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("select=\"//v\"", &format!("select=\"{key}\""))
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b31_named_ancestor_attribute_value() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><f a='outer'><f a='near'><n/></f></f><f p:a='wrong'><n/></f><n/><f><f a='present'><n/></f></f></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//n"><xsl:value-of select="ancestor::f/@a"/>:<xsl:value-of select="name(.)"/>;</xsl:for-each>!<xsl:value-of select="name(.)"/></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        super::super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            "outer:n;:n;:n;present:n;!",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XdmStringValueNode,
                WorkDomain::ResultNode,
            ],
        );
        assert!(
            execute(
                &compiled,
                &source,
                "cancel",
                &mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        for key in ["ancestor::p:f/@a", "ancestor::f/@p:a", "ancestor::f/g/@a"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("ancestor::f/@a", key))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_descendant_element_first_child_text_value() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><p:g>wrong</p:g><g><g> <!--break-->inner<b>nested</b>tail</g>outer</g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (strip, expected) in [("", " |"), ("<xsl:strip-space elements='*'/>", "inner|")] {
            let style = format!(
                r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="//g/text()"/>|<xsl:value-of select="//missing/text()"/></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            super::super::source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode],
            );
            for excluded in ["//g/text()[1]", "//g/comment()", "//g/a/text()"] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("//g/text()", excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}
