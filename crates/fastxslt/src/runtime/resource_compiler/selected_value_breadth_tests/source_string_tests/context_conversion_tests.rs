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

#[test]
fn variable_contains_converts_only_first_nodes_in_order() {
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/><xsl:variable name="find" select="'CY'"/>
    <xsl:template match="r"><xsl:variable name="node" select="a"/>
    <xsl:variable name="empty" select="missing"/>
    <xsl:value-of select="contains($node,$find)"/>|<xsl:value-of select="contains($find,$node)"/>|<xsl:value-of select="contains($node,$empty)"/>
    </xsl:template></xsl:stylesheet>"#;
    for is_selected in [false, true] {
        let program = compiler_program(style, is_selected);
        for (xml, expected) in [
            ("<r><a>XC<b>Y</b></a></r>", "true|false|true"),
            ("<r><a>C</a><a>CY</a></r>", "false|true|true"),
            ("<r/>", "false|true|true"),
        ] {
            let input = super::super::source_numbers::input(xml);
            super::super::source_arithmetic::measured_controls(
                &program,
                &input,
                expected,
                &[
                    WorkDomain::XPathOperation,
                    WorkDomain::XsltInstruction,
                    WorkDomain::ResultNode,
                ],
            );
        }
    }

    for excluded in [
        "contains($unknown,$find)",
        "contains($node,$unknown)",
        "contains($node,'Y')",
        "contains('Y',$node)",
        "contains($node/a,$find)",
        "contains($node,$find,$node)",
        "contains(string($node),$find)",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &style.replace("contains($node,$find)", excluded))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_instruction_availability_uses_legacy_names_and_proven_capabilities() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="http://www.w3.org/1999/XSL/Transform" xmlns:q="urn:other" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="/"><xsl:text>!</xsl:text><xsl:value-of select="element-available('p:text')"/></xsl:template>
    </xsl:stylesheet>"#;
    let source = super::super::source_numbers::input("<r/>");
    for (name, expected) in [
        ("p:text", "!true"),
        ("xsl:value-of", "!true"),
        ("p:stylesheet", "!false"),
        ("p:transform", "!false"),
        ("p:sequence", "!false"),
        ("p:future", "!false"),
    ] {
        let sheet = style.replace("p:text", name);
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        super::super::source_arithmetic::measured_controls(
            &program,
            &source,
            expected,
            &[WorkDomain::XsltInstruction, WorkDomain::ResultNode],
        );
    }
    for excluded in [
        "'p:copy'",
        "'p:sort'",
        "'q:text'",
        "'missing:text'",
        "'p:text:bad'",
        "' p:text'",
        "name()",
        "'p:text','p:copy'",
    ] {
        let sheet = style.replace("'p:text'", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn normalized_translation_converts_variable_values_before_mapping() {
    let source = super::super::source_numbers::input(
        "<r><a>  one&#x9;<b>two</b>   三 </a><a>unused</a></r>",
    );
    for (binding, expected) in [
        (
            r#"<xsl:variable name="s" select="'  one   two 三  '"/>"#,
            "one🌐two 三",
        ),
        (r#"<xsl:variable name="s" select="a"/>"#, "one🌐two🌐三"),
        (r#"<xsl:variable name="s" select="42"/>"#, "42"),
        (
            r#"<xsl:variable name="s" select="contains('a','a')"/>"#,
            "true",
        ),
        (
            r#"<xsl:variable name="s"><b>  one   two </b></xsl:variable>"#,
            "one🌐two",
        ),
    ] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="r">{binding}<xsl:value-of select="translate(normalize-space($s), ' ', '🌐')"/></xsl:template></xsl:stylesheet>"#
        );
        let program = compiler_program(&style, false);
        super::super::source_arithmetic::measured_controls(
            &program,
            &source,
            expected,
            &[
                WorkDomain::XPathOperation,
                WorkDomain::ResultTextByte,
                WorkDomain::ResultNode,
            ],
        );
    }
}

#[test]
fn normalized_translation_maps_once_and_coalesces_after_deletion() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="r"><xsl:variable name="s" select="a"/>[<xsl:value-of select="translate(normalize-space($s), 'aacb ', 'bx')"/>|<xsl:value-of select="translate(normalize-space($s), ' abc', '')"/>]</xsl:template></xsl:stylesheet>"#;
    let source = super::super::source_numbers::input("<r><a> a  b <b>c</b> a </a></r>");
    super::super::source_arithmetic::measured_controls(
        &compiler_program(style, false),
        &source,
        "[bb|]",
        &[
            WorkDomain::XPathOperation,
            WorkDomain::XdmStringValueNode,
            WorkDomain::ResultTextByte,
            WorkDomain::ResultNode,
        ],
    );
}

#[test]
fn selected_normalized_variable_translation_requires_visible_binding_and_literal_pair() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="r"><xsl:variable name="s" select="a"/>[<xsl:value-of select="translate(normalize-space($s), ' ', '_')"/>]</xsl:template></xsl:stylesheet>"#;
    let program = compiler_program(style, true);
    let input = super::super::source_numbers::input;
    super::super::source_arithmetic::measured_controls(
        &program,
        &input("<r><a> α <b> β </b> 三 </a><a>unused</a></r>"),
        "[α_β_三]",
        &[
            WorkDomain::XPathOperation,
            WorkDomain::XdmStringValueNode,
            WorkDomain::ResultTextByte,
            WorkDomain::ResultNode,
        ],
    );
    super::super::source_arithmetic::measured_controls(
        &program,
        &input("<r/>"),
        "[]",
        &[WorkDomain::XPathOperation, WorkDomain::ResultTextByte],
    );
    for excluded in [
        "$missing), ' ', '_'",
        "$s), ' ', $s",
        "$s), 'ab', 'cd'",
        "$s), ' ', ''",
        "$s), ' ', '_', 'x'",
        "$s/a), ' ', '_'",
        "$ s), ' ', '_'",
    ] {
        let other = style.replace("$s), ' ', '_'", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_apply_templates_availability_tracks_call_site_namespaces() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="/">
        <xsl:value-of xmlns="http://www.w3.org/1999/XSL/Transform" select="element-available('apply-templates')"/>|<xsl:value-of select="element-available('p:apply-templates')"/>|<xsl:apply-templates select="r"/>
    </xsl:template>
    <xsl:template match="r">ran</xsl:template>
    </xsl:stylesheet>"#;
    let program = compiler_program(style, true);
    let input = super::super::source_numbers::input("<r/>");
    super::super::source_arithmetic::measured_controls(
        &program,
        &input,
        "true|true|ran",
        &[WorkDomain::XsltInstruction, WorkDomain::ResultTextByte],
    );
    for replacement in ["", r#"xmlns="urn:other""#] {
        let other = style.replace(
            r#"xmlns="http://www.w3.org/1999/XSL/Transform""#,
            replacement,
        );
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_function_reporting_separates_recognition_from_capability() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="/">
        <xsl:value-of xmlns="urn:other" select="function-available('current')"/>:<xsl:value-of select="current()"/>|<xsl:value-of select="function-available('format-number')"/>:<xsl:value-of select="format-number(12345, '#,##0')"/>|<xsl:value-of select="function-available('function-available')"/>|<xsl:value-of select="function-available('future')"/>
    </xsl:template>
    </xsl:stylesheet>"#;
    let program = compiler_program(style, true);
    super::super::source_arithmetic::measured_controls(
        &program,
        &super::super::source_numbers::input("<r>ok</r>"),
        "true:ok|true:12,345|true|false",
        &[WorkDomain::XsltInstruction, WorkDomain::ResultTextByte],
    );
    for excluded in [
        "'unparsed-entity-uri'",
        "'document'",
        "'key'",
        "'id'",
        "'substring-before'",
        "'system-property'",
        "'p:current'",
        "'missing:future'",
        "'bad:name:test'",
        "'current',0",
        "name()",
    ] {
        let other = style.replace("'future'", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}
