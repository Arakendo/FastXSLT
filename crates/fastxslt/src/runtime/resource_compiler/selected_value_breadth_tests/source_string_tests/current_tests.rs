use super::*;

#[test]
fn selected_b28_bare_current_value() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:value-of select="current()"/>;<xsl:for-each select="r"><xsl:value-of select="current()"/>;<xsl:for-each select="node()"><xsl:value-of select="current()"/>|</xsl:for-each>;<xsl:value-of select="current()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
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
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, 2)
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
                "current()/@name/x",
                "count(current()/a)",
                "string(current())",
                "current(1)",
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
fn selected_b28_current_singleton_iteration() {
    for version in ["1.0", "2.0", "3.0"] {
        let singleton = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/a"><xsl:value-of select="position()"/>:<xsl:for-each select="current()"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>=<xsl:value-of select="."/></xsl:for-each>:<xsl:value-of select="position()"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &singleton)]).unwrap();
        let source = super::super::source_numbers::input("<r><a>A</a><a>B</a></r>");
        assert_eq!(
            execute(
                &compiled,
                &source,
                "singleton",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "1:1/1=A:1;2:1/1=B:2;"
        );
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:for-each select="current()"><xsl:value-of select="."/></xsl:for-each>;<xsl:for-each select="r"><xsl:for-each select="current()"><xsl:value-of select="."/></xsl:for-each>;<xsl:for-each select="node()"><xsl:for-each select="current()"><xsl:value-of select="."/></xsl:for-each>|</xsl:for-each>;<xsl:for-each select="current()"><xsl:value-of select="."/></xsl:for-each></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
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
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, 2)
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
                "current()/@name",
                "current()[1]",
                "current()/node()",
                "current(1)",
            ] {
                let excluded = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:template match="/"><xsl:for-each select="{expression}"><xsl:value-of select="."/></xsl:for-each></xsl:template></xsl:stylesheet>"#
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
fn selected_b28_current_named_attribute_value() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:value-of select="current()/@name"/>;<xsl:for-each select="r"><xsl:value-of select="current()/@name"/>;<xsl:for-each select="a"><xsl:value-of select="current()/@name"/>|</xsl:for-each>;<xsl:value-of select="current()/@name"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let source = super::super::source_numbers::input(
                "<r name='root' xmlns:p='urn:p'> <a name='é›ªðŸ˜€'/><a p:name='wrong'/><a name=''/><a name='last'/> </r>",
            );
            let expected = "!;root;é›ªðŸ˜€|||last|;root";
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
            "current()/@*",
            "current()/@p:name",
            "current()/@name[1]",
            "current()/@name/x",
            "current()/a",
            "string(current()/@name)",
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
fn selected_b28_count_current_value() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:value-of select="count(current())"/>;<xsl:for-each select="r"><xsl:value-of select="count(current())"/>;<xsl:for-each select="node()"><xsl:value-of select="count(current())"/>|</xsl:for-each>;<xsl:value-of select="count(current())"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
                ("<r>t<a>A</a><!--C--><?p D?></r>", "!1;1;1|1|1|1|;1"),
                ("<r/>", "!1;1;;1"),
                (
                    "<r> <a/> </r>",
                    if strip.is_empty() {
                        "!1;1;1|1|1|;1"
                    } else {
                        "!1;1;1|;1"
                    },
                ),
            ] {
                let source = super::super::source_numbers::input(xml);
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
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
            "count(current()/a)",
            "count(current()[1])",
            "count(current(1))",
            "following-sibling::*[count(current())][1]",
            "string(count(current()))",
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
fn selected_b28_following_sibling_current_count_value() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:for-each select="r"><xsl:for-each select="*"><xsl:value-of select="following-sibling::*[count(current())]"/>|</xsl:for-each>;<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected, has_string) in [
                (
                    "<r><a>A</a>text<!--c--><?p d?><b>B</b><a>C</a><c>D</c></r>",
                    "!B|C|D||;r",
                    true,
                ),
                ("<r><a>A</a></r>", "!|;r", false),
                (
                    "<r xmlns:p='urn:p'><a/><p:b/><c>later</c></r>",
                    "!|later||;r",
                    true,
                ),
                (
                    "<r><a/> <b> <c>雪😀</c> </b></r>",
                    if strip.is_empty() {
                        "! 雪😀 ||;r"
                    } else {
                        "!雪😀||;r"
                    },
                    true,
                ),
            ] {
                let source = super::super::source_numbers::input(xml);
                let domains = if has_string {
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ][..]
                } else {
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode][..]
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
            "preceding-sibling::*[count(current())]",
            "following-sibling::a[count(current())]",
            "following-sibling::*[current()]",
            "following-sibling::*[count(current())][1]",
            "following-sibling::*[count(current())]/@name",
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
fn selected_b28_following_current_boolean_value() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:for-each select="r/mark"><xsl:value-of select="following-sibling::ch[current()]"/>|<xsl:value-of select="(following-sibling::ch[current()])[1]"/>;<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected, has_string) in [
                (
                    "<r xmlns:p='urn:p'><ch>before</ch><mark/><p:ch>wrong</p:ch><ch>雪😀</ch><ch>later</ch></r>",
                    "!雪😀|雪😀;mark",
                    true,
                ),
                ("<r><mark/><ch/><ch>later</ch></r>", "!|;mark", true),
                ("<r><mark>nonempty</mark></r>", "!|;mark", false),
                (
                    "<r><mark/><ch> <b>A</b> </ch></r>",
                    if strip.is_empty() {
                        "! A | A ;mark"
                    } else {
                        "!A|A;mark"
                    },
                    true,
                ),
            ] {
                let source = super::super::source_numbers::input(xml);
                let domains = if has_string {
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ][..]
                } else {
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode][..]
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
            "preceding-sibling::ch[current()]",
            "following-sibling::*[current()]",
            "following-sibling::p:ch[current()]",
            "(following-sibling::ch[current()])[2]",
            "following-sibling::ch[current()]/@name",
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
fn selected_current_name_attribute_value_uses_outer_focus_and_first_match() {
    let source = super::super::source_numbers::input(
        "<r><p:n xmlns:p='urn:a' cell='1'/><q:n xmlns:q='urn:a' cell='2'>other</q:n><p:n xmlns:p='urn:b' cell='2'>first</p:n><p:n xmlns:p='urn:a' cell='2'>later</p:n><none cell='1'/></r>",
    );
    let predicate = "//*[name()=name(current()) and @cell='2']";
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r"/></xsl:template><xsl:template match="r"><xsl:apply-templates select="*[@cell='1']"/></xsl:template><xsl:template match="*"><xsl:value-of select="{predicate}"/>;</xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        super::super::source_arithmetic::measured_controls(
            &program,
            &source,
            "first;;",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XPathOperation,
                WorkDomain::XdmStringValueNode,
            ],
        );
        let invalid = style.replace("name(current())", "name(cur rent())");
        let result = selected(&[(PRINCIPAL, &invalid)]);
        if version == "1.0" {
            assert_eq!(result.unwrap_err().code, "XPST0003");
        } else {
            let compiled = result.unwrap();
            let empty = super::super::source_numbers::input("<r/>");
            assert_eq!(
                execute(
                    &compiled,
                    &empty,
                    "unreached",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                ""
            );
            assert!(
                execute(
                    &compiled,
                    &source,
                    "reached",
                    &mut InvocationControl::unbounded()
                )
                .unwrap_err()
                .contains("XPST0003")
            );
        }
        for excluded in [
            "//*[name()=name(current()) and @cell=2]",
            "//*[name()=name(current()) and @cell='2'][1]",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace(predicate, excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_current_compares_all_siblings_against_each_outer_node() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:other'><pick>B</pick><pick>A</pick><pick>Z</pick><g><v>A</v></g><g><p:id>A</p:id><v>skip</v></g><g><id>other</id><id><n>A</n></id><v>first</v><v>later</v></g><g><id>B</id><v>second</v></g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let compile = |path: &str| {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//pick"><xsl:value-of select="{path}"/>:<xsl:value-of select="."/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            selected(&[(PRINCIPAL, &style)])
        };
        for path in ["//g/v[../id=current()]", "//g/v[current() = ../id]"] {
            let program = compile(path).unwrap();
            super::super::source_arithmetic::measured_controls(
                &program,
                &source,
                "second:B;first:A;:Z;",
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::XdmStringValueNode,
                ],
            );
        }
        for path in [
            "//g/v[../p:id=current()]",
            "//g/v[../@id=current()]",
            "//g/v[../id!=current()]",
            "//g/v[../id=current()][1]",
            "//g/*[../id=current()]",
            "//g/v[../../id=current()]",
            "//g/v[../id=current()/@id]",
        ] {
            let error = compile(path).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{path}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b40_current_name_last_occurrence() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/>
      <xsl:template match="/"><xsl:apply-templates select="//*"/></xsl:template>
      <xsl:template match="*">
        <xsl:if test="not(descendant::*[name()=name(current())] | following::*[name()=name(current())])"><xsl:value-of select="name()"/>:<xsl:value-of select="position()"/>;</xsl:if>
      </xsl:template>
    </xsl:stylesheet>"#;
    for sep in [" | ", "|", "&#x9;|&#xA;"] {
        let xml = sheet.replace(" | ", sep);
        for profile in [true, false] {
            let program = compiler_program(&xml, profile);
            for (source, expected) in [
                ("<r><a><a/></a><b/><x><b/></x></r>", "r:1;a:3;x:5;b:6;"),
                (
                    "<r xmlns:p='urn:x' xmlns:q='urn:x'><p:n/><q:n/><p:n xmlns:p='urn:y'/></r>",
                    "r:1;q:n:3;p:n:4;",
                ),
                ("<a><b a='x'/><!--a--><?a text?></a>", "a:1;b:2;"),
            ] {
                super::super::source_arithmetic::measured_controls(
                    &program,
                    &super::super::source_numbers::input(source),
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XsltInstruction,
                        WorkDomain::ResultTextByte,
                    ],
                );
            }
        }
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("following::", "following-sibling::"),
        sheet.replace("current()", "cur rent()"),
        sheet.replace(" | ", "&#xA0;|"),
        sheet.replace("name(current())", "local-name(current())"),
        sheet
            .replace("not(descendant", "descendant")
            .replace("])\"", "]\""),
    ] {
        let error = selected(&[(PRINCIPAL, &excluded)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_b40_rooted_count_uses_current_lexical_name() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/>
      <xsl:template match="/">
        <xsl:value-of select="count(/descendant::*[name()=name(current())])"/>|<xsl:apply-templates select="//*"/>
      </xsl:template>
      <xsl:template match="*">
        <xsl:value-of select="name()"/>:<xsl:value-of select="count(/descendant::*[name()=name(current())])"/><xsl:text>;</xsl:text>
      </xsl:template>
    </xsl:stylesheet>"#;
    for profile in [true, false] {
        let program = compiler_program(sheet, profile);
        for (xml, expected) in [
            ("<r><n><n/></n><b><n/></b></r>", "0|r:1;n:3;n:3;b:1;n:3;"),
            (
                "<r xmlns:p='urn:x' xmlns:q='urn:x'><p:n/><q:n/><p:n xmlns:p='urn:y'/></r>",
                "0|r:1;p:n:2;q:n:1;p:n:2;",
            ),
            ("<n n='n'>n<!--n--><?n n?></n>", "0|n:1;"),
        ] {
            super::super::source_arithmetic::measured_controls(
                &program,
                &super::super::source_numbers::input(xml),
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("/descendant::", "descendant::"),
        sheet.replace("name(current())", "name(.)"),
        sheet.replace("current()", "cur rent()"),
        sheet.replace("name()=", "local-name()="),
    ] {
        let error = selected(&[(PRINCIPAL, &excluded)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported);
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

fn named_children_sheet(operand: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="r"><xsl:for-each select="a">
          <xsl:variable name="wanted" select="'a'"/>
          <xsl:for-each select="//*[name()={operand}]/*">
            <xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/><xsl:text>;</xsl:text>
          </xsl:for-each>
          <xsl:value-of select="name()"/>
        </xsl:for-each></xsl:template>
    </xsl:stylesheet>"#
    )
}

#[test]
fn nested_named_children_follow_document_order() {
    let source = super::super::source_numbers::input("<r><a><a>t<x/><!--c--></a><y/></a></r>");
    let mut measured = InvocationControl::unbounded();
    let children = crate::runtime::golden_runtime_experiment::xslt10_current_name::select_children_of_named_elements(
        &source, "a", "measure", &mut measured,
    ).unwrap();
    assert_eq!(children.len(), 3);
    // Seven descendant visits plus five children of matching parents.
    assert_eq!(measured.consumed(WorkDomain::XPathNodeVisit), 12);
    for operand in ["name(current())", "$wanted"] {
        let program = compiler_program(&named_children_sheet(operand), false);
        super::super::source_arithmetic::measured_controls(
            &program,
            &source,
            "1/3:a;2/3:x;3/3:y;a",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
        );
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 6);
        assert!(
            execute(&program, &source, "cancel", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &program,
                &source,
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "1/3:a;2/3:x;3/3:y;a"
        );
    }
}

#[test]
fn selected_current_name_child_iteration() {
    let sheet = named_children_sheet("name(current())");
    let program = compiler_program(&sheet, true);
    for (xml, expected) in [
        (
            "<r><a><a>t<x/><!--c--></a><y/></a></r>",
            "1/3:a;2/3:x;3/3:y;a",
        ),
        (
            "<r xmlns:p='urn:p'><a/><z><p:a><skip/></p:a><a><b/></a></z></r>",
            "1/1:b;a",
        ),
        ("<r><a>text</a></r>", "a"),
    ] {
        super::super::source_arithmetic::measured_controls(
            &program,
            &super::super::source_numbers::input(xml),
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
        );
    }
    for excluded in [
        named_children_sheet("$wanted"),
        sheet.replace("1.0", "2.0"),
        sheet.replace("name(current())", "name(.)"),
        sheet.replace("current()", "cur rent()"),
        sheet.replace(r#"]/*">"#, r#"]/*"><xsl:sort select="."/>"#),
        sheet.replace("]/*", "]/*[1]"),
    ] {
        let error = selected(&[(PRINCIPAL, &excluded)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported);
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

const PRIOR_CURRENT: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
  <xsl:output method="text"/>
  <xsl:template match="/"><xsl:for-each select="/descendant::*">
    <xsl:variable name="candidate" select="position()"/>
    <xsl:if test="not(/descendant::*[position() &lt; $candidate and name()=name(current())])">
      <xsl:value-of select="name()"/>:<xsl:value-of select="position()"/><xsl:text>;</xsl:text>
    </xsl:if>
  </xsl:for-each></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn selected_b40_prior_current_name_respects_position_and_lexical_name() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:x' xmlns:q='urn:x'><p:a/><b><q:a/><p:a xmlns:p='urn:y'/></b><b/><c/></r>",
    );
    for sheet in [
        PRIOR_CURRENT.to_owned(),
        PRIOR_CURRENT
            .replace("candidate", "and")
            .replace(" and ", "&#x9;and&#xA;"),
    ] {
        for profile in [true, false] {
            let program = compiler_program(&sheet, profile);
            super::super::source_arithmetic::measured_controls(
                &program,
                &source,
                "r:1;p:a:2;b:3;q:a:4;c:7;",
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
}

#[test]
fn selected_b40_prior_current_name_requires_position_proof() {
    for sheet in [
        PRIOR_CURRENT.replace("1.0", "2.0"),
        PRIOR_CURRENT.replace("not(/descendant", "not(descendant"),
        PRIOR_CURRENT.replace(" and ", "and "),
        PRIOR_CURRENT.replace(r#"select="position()"/>"#, r#"select="'2'"/>"#),
        PRIOR_CURRENT.replace(r#"select="position()"/>"#, r#"select="x"/>"#),
        PRIOR_CURRENT.replace("<xsl:if", "<xsl:text>!</xsl:text><xsl:if"),
        PRIOR_CURRENT.replace("name(current())", "$candidate"),
    ] {
        let error = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{sheet}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    let missing = PRIOR_CURRENT.replace("$candidate", "$missing");
    assert_eq!(
        selected(&[(PRINCIPAL, &missing)]).unwrap_err().code,
        "XPST0008"
    );
}

#[test]
fn selected_b40_prior_name_requires_adjacent_numeric_and_name_slots() {
    let name = r#"<xsl:variable name="brand" select="name()"/>"#;
    let sheet = PRIOR_CURRENT
        .replace("<xsl:if", &format!("{name}<xsl:if"))
        .replace("name(current())", " $brand");
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:x' xmlns:q='urn:x'><p:a/><b><q:a/><p:a xmlns:p='urn:y'/></b><b/><c/></r>",
    );
    for profile in [true, false] {
        let program = compiler_program(&sheet, profile);
        super::super::source_arithmetic::measured_controls(
            &program,
            &input,
            "r:1;p:a:2;b:3;q:a:4;c:7;",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XPathOperation,
                WorkDomain::ResultTextByte,
            ],
        );
    }
    let position = r#"<xsl:variable name="candidate" select="position()"/>"#;
    for other in [
        sheet.replace("1.0", "2.0"),
        sheet.replace(name, &name.replace("name()", "'a'")),
        sheet.replace(name, &name.replace("name()", "x")),
        sheet.replace(position, &position.replace("position()", "x")),
        sheet.replace(name, position).replacen(position, name, 1),
        sheet.replace("not(/descendant", "not(descendant"),
        sheet.replace("<xsl:if", "<xsl:text>!</xsl:text><xsl:if"),
    ] {
        let error = selected(&[(PRINCIPAL, &other)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{other}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    for missing in ["$candidate", "$brand"] {
        let invalid = sheet.replace(missing, "$missing");
        assert_eq!(
            selected(&[(PRINCIPAL, &invalid)]).unwrap_err().code,
            "XPST0008"
        );
    }
}

#[test]
fn selected_b40_name_variable_survives_nested_focus() {
    let sheet = named_children_sheet("$wanted")
        .replace("select=\"'a'\"", "select=\"name()\"")
        .replace(
            r#"<xsl:for-each select="//*"#,
            r#"<xsl:for-each select="b"><xsl:for-each select="//*"#,
        )
        .replace(
            r#"<xsl:value-of select="name()"/>
        </xsl:for-each>"#,
            r#"</xsl:for-each><xsl:value-of select="name()"/>
        </xsl:for-each>"#,
        );
    let source = super::super::source_numbers::input(
        "<r><a><a><x/></a><b><wrong/></b></a><z><a><y/></a></z></r>",
    );
    for profile in [true, false] {
        let program = compiler_program(&sheet, profile);
        super::super::source_arithmetic::measured_controls(
            &program,
            &source,
            "1/4:a;2/4:x;3/4:b;4/4:y;a",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
        );
    }
    let decl = r#"<xsl:variable name="wanted" select="name()"/>"#;
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace(decl, &decl.replace("name()", "x")),
        sheet.replace(decl, &format!("<xsl:if test=\"true()\">{decl}</xsl:if>")),
        sheet.replace(decl, "").replace(
            "<xsl:output",
            r#"<xsl:variable name="wanted" select="'a'"/><xsl:output"#,
        ),
        sheet.replace("//*[name()=$wanted]/*", "$wanted"),
        sheet.replace(r#"]/*">"#, r#"]/*"><xsl:sort select="."/>"#),
    ] {
        let error = selected(&[(PRINCIPAL, &excluded)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{excluded}");
    }
}

#[test]
fn selected_b40_prior_child_positions_restart_for_each_parent() {
    let predicate =
        "not(//*[name()=$wanted]/*[position() &lt; $candidate and name()=name(current())])";
    let sheet = named_children_sheet("$wanted")
        .replace("select=\"'a'\"", "select=\"name()\"")
        .replace(r#"<xsl:value-of select="position()"/>"#, &format!(r#"<xsl:variable name="candidate" select="position()"/><xsl:if test="{predicate}"><xsl:value-of select="position()"/>"#))
        .replace("<xsl:text>;</xsl:text>", "<xsl:text>;</xsl:text></xsl:if>");
    // The second parent's first child suppresses even the first y at outer position 3.
    let source =
        super::super::source_numbers::input("<r><a><x/>text<x/><y/></a><z><a><y/><z/></a></z></r>");
    for profile in [true, false] {
        let program = compiler_program(&sheet, profile);
        super::super::source_arithmetic::measured_controls(
            &program,
            &source,
            "1/5:x;a",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XPathOperation,
                WorkDomain::ResultTextByte,
            ],
        );
    }
    for missing in ["$wanted", "$candidate"] {
        let invalid = sheet.replace(predicate, &predicate.replace(missing, "$missing"));
        assert_eq!(
            selected(&[(PRINCIPAL, &invalid)]).unwrap_err().code,
            "XPST0008"
        );
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace(
            r#"name="candidate" select="position()""#,
            r#"name="candidate" select="x""#,
        ),
        sheet.replace(predicate, &predicate.replace("$wanted", "$candidate")),
        sheet.replace("name(current())", "$wanted"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}
