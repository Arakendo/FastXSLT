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
