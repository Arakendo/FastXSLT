use super::*;

#[test]
fn selected_b28_descendant_or_attribute_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A'><v>target</v></a><a id='B' squish=''><v>no</v></a><a id='C'><v>miss</v><v>target</v></a><a id='D'><v>tar<b/>get</v></a><a id='E'><v>miss</v></a><a id='F' p:squish=''><v>no</v></a><p:a id='G' squish=''><v>target</v></p:a><a id='H'/><a id='I'><v/></a><a id='J'>target</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                (
                    "a[('target'=descendant::*) or @squish]",
                    "1/4:A;2/4:B;3/4:C;4/4:D;!r",
                ),
                (
                    "a['target'=descendant::* or @squish]",
                    "1/4:A;2/4:B;3/4:C;4/4:D;!r",
                ),
                ("a[(''=descendant::*) or @squish]", "1/3:B;2/3:D;3/3:I;!r"),
                ("a[('absent'=descendant::*) or @squish]", "1/1:B;!r"),
                ("a[('absent'=descendant::*) or @missing]", "!r"),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::ResultNode,
                    ],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "active-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, 1)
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
                "a[(descendant::*='target') or @squish]",
                "a[('target'!=descendant::*) or @squish]",
                "a[('target'=child::*) or @squish]",
                "a[('target'=descendant::*) or @p:squish]",
                "*[('target'=descendant::*) or @squish]",
                "a[('target'=descendant::*) or @squish or @x]",
                "a[not(('target'=descendant::*) or @squish)]",
                "a[('target'=descendant::*) or @squish]/b",
                "a[($v=descendant::*) or @squish]",
            ] {
                assert_eq!(
                    iteration_program(version, strip, selection)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}

#[test]
fn selected_b28_negated_descendant_or_attribute_value() {
    let program = |version: &str, strip: &str, selection: &str| {
        selected(&[(
            PRINCIPAL,
            &format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">!<xsl:value-of select="{selection}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            ),
        )])
    };
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (xml, expected) in [
                (
                    "<r><a><v>miss</v><v>target</v></a><a squish=''><v>attribute</v></a><a><v>first</v></a><a><v>second</v></a></r>",
                    "!first",
                ),
                ("<r><a><v>tar<b/>get</v></a><a><v>next</v></a></r>", "!next"),
                ("<r><a/><a><v>later</v></a></r>", "!"),
                ("<r><a><v/></a><a><v>later</v></a></r>", "!"),
                (
                    "<r xmlns:p='urn:p'><p:a><v>wrong</v></p:a><a p:squish=''><v>right</v></a></r>",
                    "!right",
                ),
                (
                    "<r> <a><v>target</v></a><a squish='false'><v>excluded</v></a></r>",
                    "!",
                ),
            ] {
                let source = super::super::super::source_numbers::input(xml);
                let compiled = program(
                    version,
                    strip,
                    "a[not(('target'=descendant::*) or @squish)]",
                )
                .unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, 1)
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
                "a[('target'=descendant::*) or @squish]",
                "a[not(('target'!=descendant::*) or @squish)]",
                "a[not(('target'=descendant::*) or @p:squish)]",
                "a[not(('target'=descendant::*) or @squish or @x)]",
                "a[not(not(('target'=descendant::*) or @squish))]",
                "a[not(('target'=descendant::*) or @squish)]/b",
            ] {
                assert_eq!(
                    program(version, strip, selection).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}

#[test]
fn selected_b28_descendant_child_count_selection() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A'> <b/><b/><b/><c><b/></c></a><a id='B'><b/><b/><p:b/></a><wrap><a id='C'><b/><b/><b/></a></wrap><a id='D'/><p:a id='E'><b/><b/><b/></p:a><a id='F'><b/><c><b/></c></a></r>",
    );
    let program = |version: &str, strip: &str, path: &str| {
        selected(&[(
            PRINCIPAL,
            &format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="count({path})"/>|<xsl:for-each select="{path}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            ),
        )])
    };
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (path, expected) in [
                ("//a[count(./b) = 3]", "2|1/2:A;2/2:C;!r"),
                ("//a[count(./b)=2]", "1|1/1:B;!r"),
                ("//a[count(./b)=1]", "1|1/1:F;!r"),
                ("//a[count(./b)=0]", "1|1/1:D;!r"),
                ("//a[count(./b)=128]", "0|!r"),
            ] {
                let compiled = program(version, strip, path).unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 2)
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
            for path in [
                "//a[count(b)=3]",
                "//a[count(./*)=3]",
                "//*[count(./b)=3]",
                "//a[count(./p:b)=3]",
                "//a[count(./b)>3]",
                "//a[count(./b)=129]",
                "//a[count(./b)=+3]",
                "//a[count(./b)=3.0]",
                "//a[count(./b)=$v]",
                "//a[count(./b)=3]/b",
            ] {
                assert_eq!(
                    program(version, strip, path).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{path}"
                );
            }
        }
    }
}

#[test]
fn selected_b28_named_following_sibling_if() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A'/><b id='B'/><a id='C'/><p:a id='D'/></r>",
    );
    let program = |version: &str, strip: &str, condition: &str, choose: bool| {
        let branch = if choose {
            format!(
                r#"<xsl:choose><xsl:when test="{condition}">+</xsl:when><xsl:otherwise>-</xsl:otherwise></xsl:choose>"#
            )
        } else {
            format!(r#"<xsl:if test="{condition}">+</xsl:if>"#)
        };
        selected(&[(
            PRINCIPAL,
            &format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="*"><xsl:value-of select="@id"/>{branch};</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            ),
        )])
    };
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (condition, expected) in [
                ("following-sibling::a", "A+;B+;C;D;!r"),
                ("following-sibling::b", "A+;B;C;D;!r"),
                ("following-sibling::missing", "A;B;C;D;!r"),
            ] {
                let compiled = program(version, strip, condition, false).unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 2)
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
            for condition in [
                "following-sibling::*",
                "following-sibling::p:a",
                "preceding-sibling::a",
                "(following-sibling::a)",
                "following-sibling::a or @x",
                "following-sibling::a[1]",
                "following-sibling::a/b",
            ] {
                assert_eq!(
                    program(version, strip, condition, false)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{condition}"
                );
            }
            assert_eq!(
                program(version, strip, "following-sibling::a", true)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b28_child_descendant_indexed_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <chapter><p:footnote id='wrong'/><footnote id='A'/><footnote id='B'/><s><footnote id='C'/><footnote id='D'/></s></chapter><chapter><footnote id='E'/><footnote id='F'/></chapter><p:chapter><footnote id='wrong'/></p:chapter> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("chapter//footnote[1]", "1/3:A;2/3:C;3/3:E;!r"),
                ("chapter//footnote[2]", "1/3:B;2/3:D;3/3:F;!r"),
                ("chapter//footnote[0]", "!r"),
                ("chapter//footnote[128]", "!r"),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
        for selection in [
            "chapter//footnote[129]",
            "chapter//footnote[-1]",
            "chapter//footnote[1.0]",
            "(chapter//footnote)[129]",
            "p:chapter//footnote[1]",
            "chapter//p:footnote[1]",
            "chapter//*[1]",
            "chapter//footnote[1]/@id",
        ] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b28_grouped_descendant_indexed_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <chapter><p:footnote id='wrong'/><footnote id='A'/><footnote id='B'/><s><footnote id='C'/><footnote id='D'/></s></chapter><chapter><footnote id='E'/><footnote id='F'/></chapter><p:chapter><footnote id='wrong'/></p:chapter> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (index, expected) in [
                (0, "!r"),
                (1, "1/1:A;!r"),
                (2, "1/1:B;!r"),
                (3, "1/1:C;!r"),
                (5, "1/1:E;!r"),
                (6, "1/1:F;!r"),
                (128, "!r"),
            ] {
                let compiled =
                    iteration_program(version, strip, &format!("(chapter//footnote)[{index}]"))
                        .unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
        for selection in [
            "((chapter//footnote))[2]",
            "(chapter//footnote)[129]",
            "(chapter//footnote)[-1]",
            "(chapter//footnote)[2.0]",
            "(chapter//footnote)[2]/@id",
            "(chapter//*)[2]",
            "(chapter//p:footnote)[2]",
        ] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b28_explicit_descendant_indexed_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <chapter><p:footnote id='wrong'/><footnote id='A'/><s><footnote id='B'/><footnote id='C'/></s><footnote id='D'/></chapter><chapter><footnote id='E'/><s><footnote id='F'/></s></chapter><p:chapter><footnote id='wrong'/></p:chapter> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (index, expected) in [
                (0, "!r"),
                (1, "1/2:A;2/2:E;!r"),
                (2, "1/2:B;2/2:F;!r"),
                (3, "1/1:C;!r"),
                (4, "1/1:D;!r"),
                (128, "!r"),
            ] {
                let compiled = iteration_program(
                    version,
                    strip,
                    &format!("chapter/descendant::footnote[{index}]"),
                )
                .unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
        for selection in [
            "(chapter/descendant::footnote)[2]",
            "chapter/descendant::footnote[129]",
            "chapter/descendant::footnote[-1]",
            "chapter/descendant::footnote[2.0]",
            "chapter/descendant::footnote[2]/@id",
            "chapter/descendant::*[2]",
            "chapter/descendant::p:footnote[2]",
        ] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b28_sibling_descendant_union_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A'/><b id='B'/><p:a id='wrong'/><a id='C'/><mark/><a id='D'/><g><a id='E'/></g> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("preceding-sibling::a|//b", "1/3:A;2/3:B;3/3:C;!mark"),
                ("//b | preceding-sibling::a", "1/3:A;2/3:B;3/3:C;!mark"),
                ("preceding-sibling::a|//a", "1/4:A;2/4:C;3/4:D;4/4:E;!mark"),
                ("preceding-sibling::missing|//b", "1/1:B;!mark"),
                ("preceding-sibling::missing|//absent", "!mark"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/mark"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
        for selection in [
            "following-sibling::a|//b",
            "preceding-sibling::*|//b",
            "preceding-sibling::p:a|//b",
            "preceding-sibling::a|//b|//c",
            "preceding-sibling::a[1]|//b",
            "preceding-sibling::a|//b/c",
        ] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b28_grouped_descendant_attribute_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <section title='A'><a title='雪😀'/><a p:title='wrong'/><s><b title='C'/></s></section><section title='D'><a title=''/><b title='F'/></section><p:section title='wrong'/> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (index, expected) in [
                (0, "!r"),
                (1, "1/1:title=A;!r"),
                (2, "1/1:title=雪😀;!r"),
                (3, "1/1:title=C;!r"),
                (4, "1/1:title=D;!r"),
                (5, "1/1:title=;!r"),
                (6, "1/1:title=F;!r"),
                (128, "!r"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="(section//@title)[{index}]"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>=<xsl:value-of select="."/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
        for selection in [
            "section//@title[2]",
            "(section//@*)[2]",
            "(section//@p:title)[2]",
            "(p:section//@title)[2]",
            "(section//@title)[129]",
            "(section//@title)[2]/..",
        ] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b28_bare_parent_iteration() {
    let source = super::super::super::source_numbers::input("<r> <a id='x'/><a/> </r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="..">bad</xsl:for-each>!<xsl:for-each select="r"><xsl:for-each select=".."><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:for-each><xsl:for-each select="a"><xsl:for-each select=".."><xsl:value-of select="name()"/></xsl:for-each>:<xsl:value-of select="name()"/>;</xsl:for-each></xsl:for-each><xsl:for-each select="(r//@id)[1]"><xsl:for-each select=".."><xsl:value-of select="name()"/></xsl:for-each>:<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let expected = "!1/1:;r:a;r:a;a:id";
            super::super::super::source_arithmetic::measured_controls(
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
        for selection in ["../..", "parent::*", "parent::a", "..[1]"] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b28_ancestor_iteration() {
    let source = super::super::super::source_numbers::input("<r> <a><b id='x'/></a> </r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (axis, focus, expected) in [
                ("ancestor::*", "(r//@id)[1]", "!1/3:r;2/3:a;3/3:b;!id"),
                (
                    "ancestor::node()",
                    "(r//@id)[1]",
                    "!1/4:;2/4:r;3/4:a;4/4:b;!id",
                ),
                ("ancestor::*", "r/a/b", "!1/2:r;2/2:a;!b"),
                ("ancestor::node()", "r/a/b", "!1/3:;2/3:r;3/3:a;!b"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{axis}">bad</xsl:for-each>!<xsl:for-each select="{focus}"><xsl:for-each select="{axis}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
        for selection in ["ancestor::a", "ancestor::*[1]", "ancestor::node()/a"] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b28_rooted_all_element_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'>text<a><b/></a><!--c--><?p d?><p:c id='x'/><d xmlns='urn:d'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/a"><xsl:for-each select="//*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let expected = "1/5:r;2/5:a;3/5:b;4/5:p:c;5/5:d;!a";
            let empty = super::super::super::source_numbers::input("<other/>");
            assert_eq!(
                execute(
                    &compiled,
                    &empty,
                    "empty-outer",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                ""
            );
            super::super::super::source_arithmetic::measured_controls(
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
        for selection in ["//*[1]", "//*[@id]", "//*/@id"] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b29_qualified_child_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:q='urn:p' xmlns:p='urn:other'> <q:a>A</q:a><a>plain</a><p:a>X</p:a><b><q:a>nested</q:a></b><a xmlns='urn:p'>B</a> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (uri, expected) in [
                ("urn:p", "1/2:A;2/2:B;!r"),
                ("urn:other", "1/1:X;!r"),
                ("urn:absent", "!r"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:unused" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each xmlns:p="{uri}" select="p:a"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
        let failure = iteration_program(version, "", "unbound:a").unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0081"));
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
        for selection in [
            "p:a/b",
            "r/p:a",
            "//p:a",
            "p:*",
            "*:a",
            "p:a[1]",
            "child::p:a",
        ] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b29_child_path_attribute_iteration() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="a/b/n/@v"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>=<xsl:value-of select="."/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
                (
                    "<r> <a><b><n v='B'/><n/><n v='A'/></b></a> </r>",
                    "1/2:v=B;2/2:v=A;!r",
                ),
                (
                    "<r><a><b><n v=''/></b></a><a><b><n v='雪'/></b></a></r>",
                    "1/2:v=;2/2:v=雪;!r",
                ),
                (
                    "<r xmlns:p='urn:p'><p:a><b><n v='bad'/></b></p:a><a><b><n p:v='bad'/><n v='yes'/></b></a></r>",
                    "1/1:v=yes;!r",
                ),
                ("<r><a><b><n/></b></a></r>", "!r"),
            ] {
                let source = super::super::super::source_numbers::input(xml);
                super::super::super::source_arithmetic::measured_controls(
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
        for selection in ["a/@v", "a/b/c/d/e/f/g/h/@v"] {
            assert!(
                iteration_program(version, "", selection).is_ok(),
                "{selection}"
            );
        }
        for selection in [
            "a/b/c/d/e/f/g/h/i/@v",
            "/a/b/@v",
            "a//b/@v",
            "a/b/@*",
            "a/b/@p:v",
            "a/p:b/@v",
            "a/b/@v[1]",
            "a/b[1]/@v",
        ] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b29_grandparent_child_first_iteration() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/a/x"><xsl:for-each select="../../a/b[1]"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
                (
                    "<r> <a><x/><b>B</b><b>skip</b></a><a><b>A</b><b>skip</b></a> </r>",
                    "1/2:B;2/2:A;!x",
                ),
                ("<r><a><x/></a><a><b>only</b></a></r>", "1/1:only;!x"),
                (
                    "<r xmlns:p='urn:p'><a><x/><p:b>skip</p:b><b>yes</b></a><p:a><b>skip</b></p:a></r>",
                    "1/1:yes;!x",
                ),
                ("<r><a><x/></a></r>", "!x"),
            ] {
                let source = super::super::super::source_numbers::input(xml);
                super::super::super::source_arithmetic::measured_controls(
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
            let shallow = style.replace("r/a/x", "r");
            let shallow = selected(&[(PRINCIPAL, &shallow)]).unwrap();
            let source = super::super::super::source_numbers::input("<r><a><b>wrong</b></a></r>");
            assert_eq!(
                execute(
                    &shallow,
                    &source,
                    "shallow",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "!r"
            );
        }
        for selection in [
            "../a/b[1]",
            "../../../a/b[1]",
            "../../a/b[2]",
            "(../../a/b)[1]",
            "../../p:a/b[1]",
            "../../a/*[1]",
            "../../a/b[1]/c",
        ] {
            assert_eq!(
                iteration_program(version, "", selection)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

#[test]
fn selected_b29_descendant_parent_attribute_iteration() {
    let input = super::super::super::source_numbers::input(
        "<doc xmlns:p='urn:p' pick='yes'> <g pick='yes'><a id='A'/><p:a id='N'/><h><a id='B' pick='yes'/></h><g pick='yes'><a id='C'/></g></g><g pick='YES'><a id='D'/></g><g p:pick='yes'><a id='E'/></g><g><a id='F'/></g></doc>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/>{strip}<xsl:template match="/"><xsl:for-each select="doc//a[../@pick='yes']"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each>!</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let expected = "A:1/2;C:2/2;!";
            super::super::super::source_arithmetic::measured_controls(
                &compiled,
                &input,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &input,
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
                    &input,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            for path in [
                "doc//a[../../@pick='yes']",
                "doc//a[../@pick!='yes']",
                "doc//a['yes'=../@pick]",
                "doc//a[../@p:pick='yes']",
                "doc//a[../@pick='yes'][1]",
            ] {
                let guarded = style.replace("doc//a[../@pick='yes']", path);
                assert_eq!(
                    selected(&[(PRINCIPAL, &guarded)]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{path}"
                );
            }
        }
    }
}

#[test]
fn selected_b29_descendant_child_presence_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <focus/><item id='A'><photo/><item id='B'><photo/><photo/></item></item><item id='C'><g><photo/></g></item><item id='D'><p:photo/></item><p:item id='E'><photo/></p:item><item id='F'>photo</item><item id='G'><photo xmlns='urn:p'/></item></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:for-each select="//item[photo]"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let expected = "A:1/2;B:2/2;!focus";
            super::super::super::source_arithmetic::measured_controls(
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
            for excluded in [
                "//item[g/photo]",
                "//item[photo][1]",
                "//item[photo or other]",
                "//item[p:photo]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("//item[photo]", excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{excluded}"
                );
            }
            let empty = selected(&[(PRINCIPAL, &style.replace("//item[photo]", "//item[absent]"))])
                .unwrap();
            assert_eq!(
                execute(
                    &empty,
                    &source,
                    "empty",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "!focus"
            );
        }
    }
}

#[test]
fn selected_b29_descendant_child_presence_value() {
    for version in ["1.0", "2.0", "3.0"] {
        for (strip, xml, expected) in [
            (
                "",
                "<r><focus/><item>skip</item><item>A<photo>B<n>C</n></photo>D</item><item><photo/>later</item></r>",
                "[ABCD]focus",
            ),
            (
                "",
                "<r><focus/><item><photo/></item><item><photo/>later</item></r>",
                "[]focus",
            ),
            (
                "",
                "<r xmlns:p='urn:p'><focus/><p:item><photo/>bad</p:item><item><p:photo/>bad</item><item><photo xmlns='urn:p'/>bad</item></r>",
                "[]focus",
            ),
            ("", "<r><focus/><item> <photo/> </item></r>", "[  ]focus"),
            (
                r#"<xsl:strip-space elements="*"/>"#,
                "<r><focus/><item> <photo/> </item></r>",
                "[]focus",
            ),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus">[<xsl:value-of select="//item[photo]"/>]<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let source = super::super::super::source_numbers::input(xml);
            super::super::super::source_arithmetic::measured_controls(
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
            for excluded in [
                "//item[photo][1]",
                "//item[g/photo]",
                "//item[photo or other]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("//item[photo]", excluded))])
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
fn selected_b29_rooted_attribute_equality_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <focus/><book id='A' style='textbook'><book id='B' style='textbook'/></book><book id='C' style='TEXTBOOK'/><book id='D' p:style='textbook'/><p:book id='E' style='textbook'/><book xmlns='urn:b' id='F' style='textbook'/><book id='G' style=''/><book id='H'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (literal, expected) in [
                ("'textbook'", "A:1/2;B:2/2;!focus"),
                ("''", "G:1/1;!focus"),
                ("'missing'", "!focus"),
            ] {
                let selector = format!("//book[@style={literal}]");
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:for-each select="{selector}"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                super::super::super::source_arithmetic::measured_controls(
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
                for excluded in [
                    "//book[@style!='textbook']",
                    "//book[@p:style='textbook']",
                    "//book[@style='textbook'][1]",
                    "//book[@style='textbook' or @style='other']",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &style.replace(&selector, excluded))])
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
fn selected_b40_parent_string_uses_effective_relationships() {
    let source = super::super::super::source_numbers::input(
        "<r> <a id='attr'>X<b>雪</b></a><!--skip--><?pi skip?><c>Y</c> </r>",
    );
    for (strip, whole) in [
        ("", " X雪Y "),
        (r#"<xsl:strip-space elements="*"/>"#, "X雪Y"),
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
            {strip}<xsl:output method="text"/>
            <xsl:template match="/">
              <xsl:text>[</xsl:text><xsl:value-of select=".."/>]<xsl:for-each select="r">
                <xsl:text>[</xsl:text><xsl:value-of select=".."/>]<xsl:for-each select="a">[<xsl:value-of select=".."/>]</xsl:for-each>
              </xsl:for-each>
              <xsl:for-each select="(r//@id)[1]">[<xsl:value-of select=".."/>]</xsl:for-each>
            </xsl:template>
        </xsl:stylesheet>"#
        );
        for profile in [false, true] {
            super::super::super::source_arithmetic::measured_controls(
                &compiler_program(&sheet, profile),
                &source,
                &format!("[][{whole}][{whole}][X雪]"),
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XdmStringValueNode,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
        for excluded in [
            sheet.replace("1.0", "2.0"),
            sheet.replace("..", "parent::node()"),
            sheet.replace("..", "..[1]"),
        ] {
            let error = selected(&[(PRINCIPAL, &excluded)]).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b41_document_string_uses_effective_source() {
    let source = super::super::super::source_numbers::input(
        "<!--before--><r> <a id='attr'>X<b>雪</b></a><!--skip--><?pi skip?><c>Y</c> </r><?after skip?>",
    );
    for (strip, whole) in [
        ("", " X雪Y "),
        (r#"<xsl:strip-space elements="*"/>"#, "X雪Y"),
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        {strip}<xsl:output method="text"/><xsl:template match="/">
        <xsl:text>[</xsl:text><xsl:value-of select="/"/>]<xsl:for-each select="r/a">[<xsl:value-of select="/"/>]</xsl:for-each>
        </xsl:template></xsl:stylesheet>"#
        );
        for profile in [false, true] {
            super::super::super::source_arithmetic::measured_controls(
                &compiler_program(&sheet, profile),
                &source,
                &format!("[{whole}][{whole}]"),
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XdmStringValueNode,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
        for excluded in [
            sheet.replace("1.0", "2.0"),
            sheet.replace(r#"select="/""#, r#"select="/[1]""#),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b41_comment_and_pi_first_child_values() {
    let source = super::super::super::source_numbers::input(
        "<!--before--><?pre one?><r><!--inner--><?in two?><!--later--><?in three?><a><!--deep--></a><b/></r><!--after--><?post end?>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:value-of select="comment()"/>:<xsl:value-of select="processing-instruction()"/>|<xsl:for-each select="r"><xsl:value-of select="comment()"/>:<xsl:value-of select="processing-instruction()"/>|<xsl:for-each select="b"><xsl:value-of select="comment()"/>:<xsl:value-of select="processing-instruction()"/></xsl:for-each></xsl:for-each>
        </xsl:template></xsl:stylesheet>"#;
    for profile in [false, true] {
        super::super::super::source_arithmetic::measured_controls(
            &compiler_program(sheet, profile),
            &source,
            "before:one|inner:two|:",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XdmStringValueNode,
                WorkDomain::ResultTextByte,
            ],
        );
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("comment()", "comment()[2]"),
        sheet.replace("processing-instruction()", "processing-instruction('pre')"),
        sheet.replace("comment()", "//comment()"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_b41_explicit_xml_space_is_not_inherited() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="r/a/@xml:space"/>|<xsl:value-of select="r/b/@xml:space"/>|<xsl:value-of select="r/c/@xml:space"/></xsl:template></xsl:stylesheet>"#;
    let source = super::super::super::source_numbers::input(
        "<r xml:space='preserve' xmlns:p='urn:p'><a space='x' p:space='skip' xml:space='default'/><a xml:space='preserve'/><b space='skip'/><c xml:space='preserve'/></r>",
    );
    for profile in [false, true] {
        super::super::super::source_arithmetic::measured_controls(
            &compiler_program(sheet, profile),
            &source,
            "default||preserve",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XdmStringValueNode,
                WorkDomain::ResultTextByte,
            ],
        );
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("xml:space", "xml:base"),
        sheet.replace("r/a/", "r/a/d/"),
        sheet.replace("r/a/", "r/a[1]/"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
