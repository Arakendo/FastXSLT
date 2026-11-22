//! Bounded iteration predicates reuse shared selection and invocation controls.
use super::*;

fn iteration_program(
    version: &str,
    strip: &str,
    selection: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    selected(&[(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        ),
    )])
}

#[test]
fn selected_b26_numeric_equality_iteration() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (predicate, xml, expected) in [
                (
                    "following-sibling::*=3",
                    "<r><a id='A'>0</a><a id='B'>bad</a><a id='C'>3</a></r>",
                    "1/2:A;2/2:B;!r",
                ),
                (
                    "3=following-sibling::*",
                    "<r><a id='A'>0</a><a id='B'>bad</a><a id='C'>3</a></r>",
                    "1/2:A;2/2:B;!r",
                ),
                (
                    "following-sibling::*!=3",
                    "<r><a id='A'>0</a><a id='B'>bad</a><a id='C'>3</a></r>",
                    "1/1:A;!r",
                ),
                (
                    "3!=following-sibling::*",
                    "<r><a id='A'>0</a><a id='B'>bad</a><a id='C'>3</a></r>",
                    "1/1:A;!r",
                ),
                (
                    "following-sibling::*=3",
                    "<r xmlns:p='urn:p'><a id='A'/><p:b> 3 </p:b></r>",
                    "1/1:A;!r",
                ),
                ("following-sibling::*!=3", "<r><a id='A'/></r>", "!r"),
                (
                    "following-sibling::*=3",
                    "<r><a id='A'/><b>bad</b></r>",
                    "!r",
                ),
                (
                    "following-sibling::*=0",
                    "<r><a id='A'/><b>-0</b></r>",
                    "1/1:A;!r",
                ),
                (
                    "-2=following-sibling::*",
                    "<r><a id='A'/><b>-2</b></r>",
                    "1/1:A;!r",
                ),
            ] {
                let compiled =
                    iteration_program(version, strip, &format!("a[{predicate}]")).unwrap();
                let source = super::super::source_numbers::input(xml);
                let domains = if expected == "!r" {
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
            }
            for selection in [
                "a[following-sibling::*&lt;3.5]",
                "a[following-sibling::b=3]",
                "a[descendant::*=3]",
                "a[following-sibling::*=3.5]",
                "a[following-sibling::*=+3]",
                "a[following-sibling::*=2147483648]",
                "a[following-sibling::*=$v]",
                "a[following-sibling::*=3]/b",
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
fn selected_b26_numeric_relational_iteration() {
    let source = super::super::source_numbers::input(
        "<r><a id='A'>0</a><a id='B'>2</a><a id='C'>bad</a><a id='D'>3</a><a id='E'>4</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (op, reverse, expected) in [
                ("<", ">", "1/1:A;!r"),
                ("<=", ">=", "1/3:A;2/3:B;3/3:C;!r"),
                (">", "<", "1/4:A;2/4:B;3/4:C;4/4:D;!r"),
                (">=", "<=", "1/4:A;2/4:B;3/4:C;4/4:D;!r"),
            ] {
                for predicate in [
                    format!("following-sibling::*{op}3"),
                    format!("3{reverse}following-sibling::*"),
                ] {
                    let selection = format!("a[{predicate}]").replace('<', "&lt;");
                    let compiled = iteration_program(version, strip, &selection).unwrap();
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
                    for xml in ["<r><a id='A'/><b>bad</b></r>", "<r><a id='A'/></r>"] {
                        let empty = super::super::source_numbers::input(xml);
                        assert_eq!(
                            execute(
                                &compiled,
                                &empty,
                                "nan-empty",
                                &mut InvocationControl::unbounded()
                            )
                            .unwrap(),
                            "!r"
                        );
                    }
                }
            }
            signed_iteration_edges(version, strip);
            for selection in [
                "a[following-sibling::*&lt;3.5]",
                "a[following-sibling::*&gt;$v]",
                "a[following-sibling::b&gt;3]",
                "a[descendant::*&lt;3]",
                "a[following-sibling::*&lt;3]/b",
                "a[following-sibling::*&gt;3 or @x]",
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

fn signed_iteration_edges(version: &str, strip: &str) {
    for (predicate, xml, expected) in [
        (
            "following-sibling::* &lt; -1",
            "<r><a id='A'/><b>-2</b></r>",
            "1/1:A;!r",
        ),
        (
            "-1 &gt; following-sibling::*",
            "<r><a id='A'/><b>-2</b></r>",
            "1/1:A;!r",
        ),
        (
            "following-sibling::* &lt;= 0",
            "<r><a id='A'/><b>-0</b></r>",
            "1/1:A;!r",
        ),
        (
            "following-sibling::* &gt; 0",
            "<r><a id='A'/><b>-0</b></r>",
            "!r",
        ),
    ] {
        let compiled = iteration_program(version, strip, &format!("a[{predicate}]")).unwrap();
        let input = super::super::source_numbers::input(xml);
        assert_eq!(
            execute(
                &compiled,
                &input,
                "signed",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn selected_b26_boolean_existence_iteration() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for predicate in [
                "true()=following-sibling::*",
                "following-sibling::*=true()",
                "false()!=following-sibling::*",
                "following-sibling::*!=false()",
            ] {
                let compiled =
                    iteration_program(version, strip, &format!("a[{predicate}]")).unwrap();
                for (xml, expected) in [
                    (
                        "<r><a id='A'/><a id='B'>0</a><a id='C'/></r>",
                        "1/2:A;2/2:B;!r",
                    ),
                    ("<r xmlns:p='urn:p'><a id='A'/><p:b/></r>", "1/1:A;!r"),
                    ("<r><a id='A'/>text<!--c--><?p v?></r>", "!r"),
                    ("<r><a id='A'/></r>", "!r"),
                    ("<r> </r>", "!r"),
                ] {
                    let source = super::super::source_numbers::input(xml);
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &source,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for selection in [
                "a[following-sibling::*=false()]",
                "a[true()!=following-sibling::*]",
                "a[following-sibling::b=true()]",
                "a[descendant::*=true()]",
                "a[following-sibling::*=true()]/b",
                "a[following-sibling::*=true() or @id]",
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
fn selected_b26_explicit_named_child_iteration() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for selection in ["child::a", "child :: a", "child&#x9;::&#xA;a"] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                for (xml, expected) in [
                    (
                        "<r><a id='A'/><a id='B'/><g><a id='nested'/></g></r>",
                        "1/2:A;2/2:B;!r",
                    ),
                    (
                        "<r xmlns:p='urn:p'><p:a id='wrong'/><a id='A'/></r>",
                        "1/1:A;!r",
                    ),
                    ("<r><a xmlns='urn:default' id='wrong'/></r>", "!r"),
                    ("<r> text<!--c--><?p v?></r>", "!r"),
                ] {
                    let source = super::super::source_numbers::input(xml);
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &source,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for selection in [
                "child::*",
                "child::a/b",
                "child::p:a",
                "child::a[1]",
                "parent::a",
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
fn selected_b26_constant_position_iteration() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><p:a id='wrong'/><a id='A'/><a id='B'/><a id='C'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (predicate, expected) in [
                ("3-2", "1/1:A;!r"),
                ("1+1", "1/1:B;!r"),
                ("2*2-1", "1/1:C;!r"),
                ("floor(4 div 2)", "1/1:B;!r"),
                ("5 mod 3", "1/1:B;!r"),
                ("(2+2)*2", "!r"),
            ] {
                let compiled =
                    iteration_program(version, strip, &format!("a[{predicate}]")).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                let empty = super::super::source_numbers::input("<r/>");
                assert_eq!(
                    execute(
                        &compiled,
                        &empty,
                        "empty",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    "!r"
                );
            }
            for selection in [
                "a[1-2]",
                "a[1-1]",
                "a[101-99]",
                "a[1+1+1+1+1+1+1]",
                "a[(((((((((1)))))))))]",
                "a[1 div 0]",
                "a[$n+1]",
                "a[ceiling(3 div 2)]",
                "a[floor(5 div 2)]",
                "a[3-2]/b",
                "*[3-2]",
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
fn selected_b26_explicit_child_kind_iteration() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("child::node()", "1/4:T;2/4:C;3/4:P;4/4:E;!r"),
                ("child :: node()", "1/4:T;2/4:C;3/4:P;4/4:E;!r"),
                ("child::text()", "1/1:T;!r"),
                ("child::comment()", "1/1:C;!r"),
                ("child::processing-instruction()", "1/1:P;!r"),
            ] {
                let sheet = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
                let source = super::super::source_numbers::input(
                    "<r attr='wrong'>T<!--C--><?p P?><a>E</a></r>",
                );
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::ResultNode,
                        WorkDomain::XdmStringValueNode,
                    ],
                );
                if selection == "child::node()" {
                    let spaced = super::super::source_numbers::input("<r> <a>E</a> </r>");
                    let expected = if strip.is_empty() {
                        "1/3: ;2/3:E;3/3: ;!r"
                    } else {
                        "1/1:E;!r"
                    };
                    assert_eq!(
                        execute(
                            &compiled,
                            &spaced,
                            "visibility",
                            &mut InvocationControl::unbounded()
                        )
                        .unwrap(),
                        expected
                    );
                }
            }
            for selection in [
                "child::node()[1]",
                "child::text()/..",
                "child::processing-instruction('p')",
                "attribute::node()",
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
fn selected_b26_named_child_descendant_iteration() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let compiled = iteration_program(version, strip, "a//a").unwrap();
            for (xml, expected) in [
                (
                    "<r><a id='self'><a id='A'><a id='B'/></a><g><a id='C'/></g></a><a><a id='D'/></a><g><a id='outside'/></g></r>",
                    "1/4:A;2/4:B;3/4:C;4/4:D;!r",
                ),
                (
                    "<r xmlns:p='urn:p'><p:a><a id='outside'/></p:a><a><p:a id='wrong'><a id='A'/></p:a></a></r>",
                    "1/1:A;!r",
                ),
                ("<r><a id='self'> <!--c--><?p v?></a></r>", "!r"),
                ("<r/>", "!r"),
            ] {
                let source = super::super::source_numbers::input(xml);
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
            }
            for selection in [
                "a//a[129]",
                "a//*",
                "*//a",
                "a//p:a",
                "a//a/b",
                "a/b//a",
                "a///a",
                "/a//a",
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
fn selected_b26_named_descendant_union_iteration() {
    let source = super::super::source_numbers::input(
        "<r id='R' xmlns:p='urn:p'><a id='A'><b id='B'/></a><b id='C'/><p:a id='wrong'/><g><a id='D'/></g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("//b|//a", "1/4:A;2/4:B;3/4:C;4/4:D;!r"),
                ("//a | //b | //a", "1/4:A;2/4:B;3/4:C;4/4:D;!r"),
                ("//a|//r", "1/3:R;2/3:A;3/3:D;!r"),
                ("//missing|//absent", "!r"),
                ("//a|//a|//a|//a|//a|//a|//a|//a", "1/2:A;2/2:D;!r"),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
            }
            for selection in [
                "//a|//a|//a|//a|//a|//a|//a|//a|//a",
                "//a|",
                "//a|b",
                "//a|//*",
                "//a|//p:a",
                "//a|//b[1]",
                "//a|$v",
                "(//a|//b)/c",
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
fn selected_b26_ordered_literal_conversion_iteration() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><a id='A'/><p:a id='wrong'/><a id='B'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (predicate, matches) in [
                ("0&lt;true()", true),
                ("true()&gt;0", true),
                ("false()&gt;0", false),
                ("'3.5'&lt;4", true),
                ("4&gt;'3.5'", true),
                ("'10'&lt;'2'", false),
                ("'bad'&lt;4", false),
                ("'bad'&gt;=4", false),
                ("'-2'&lt;=-2", true),
                ("true()&lt;=false()", false),
            ] {
                let compiled =
                    iteration_program(version, strip, &format!("a[{predicate}]")).unwrap();
                let expected = if matches { "1/2:A;2/2:B;!r" } else { "!r" };
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                let empty = super::super::source_numbers::input("<r/>");
                assert_eq!(
                    execute(
                        &compiled,
                        &empty,
                        "empty",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    "!r"
                );
            }
            for selection in [
                "a[1&lt;2&lt;3&lt;4]",
                "a[@n&lt;3]",
                "a[$n&lt;3]",
                "a[true()&lt;2 or @x]",
                "a[true()&lt;2]/b",
                "*[true()&lt;2]",
                "a[number('2')&lt;3]",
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
fn selected_b26_chained_literal_iteration() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><a id='A'/><p:a id='wrong'/><a id='B'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (predicate, matches) in [
                ("1&lt;2&lt;3", true),
                ("1&lt;3&lt;2", true),
                ("3&lt;2&lt;1", true),
                ("1&lt;2&lt;1", false),
                ("3&gt;2&gt;0", true),
                ("3&gt;2&gt;1", false),
                ("'bad'&lt;2&lt;1", true),
                ("'2'&lt;3&lt;true()", false),
                ("false()&lt;true()&lt;=1", true),
            ] {
                let compiled =
                    iteration_program(version, strip, &format!("a[{predicate}]")).unwrap();
                let expected = if matches { "1/2:A;2/2:B;!r" } else { "!r" };
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                let empty = super::super::source_numbers::input("<r/>");
                assert_eq!(
                    execute(
                        &compiled,
                        &empty,
                        "empty",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    "!r"
                );
            }
            for selection in [
                "a[1&lt;2&lt;3&lt;4]",
                "a[1&lt;@n&lt;3]",
                "a[1&lt;$n&lt;3]",
                "a[1&lt;2&lt;3 and @x]",
                "a[1&lt;2&lt;3]/b",
                "*[1&lt;2&lt;3]",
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
fn selected_b26_named_self_union_dispatch() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><a>A</a><b>B</b><c>C</c><p:a>wrong</p:a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |selection| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:apply-templates select="{selection}" mode="m"/>!<xsl:value-of select="name()"/>;</xsl:for-each></xsl:template><xsl:template match="*" mode="m"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template></xsl:stylesheet>"#
                )
            };
            for (selection, expected) in [
                ("self::b|self::a", "1/1:A;!a;1/1:B;!b;!c;!p:a;"),
                ("self::a | self::a | self::b", "1/1:A;!a;1/1:B;!b;!c;!p:a;"),
                ("self::missing|self::absent", "!a;!b;!c;!p:a;"),
                (
                    "self::a|self::a|self::a|self::a|self::a|self::a|self::a|self::a",
                    "1/1:A;!a;!b;!c;!p:a;",
                ),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(selection))]).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
            }
            for selection in [
                "self::a|self::a|self::a|self::a|self::a|self::a|self::a|self::a|self::a",
                "self::a|",
                "self::a|child::b",
                "self::a|self::*",
                "self::a|self::p:a",
                "self::a|self::b[1]",
                "self::a|$v",
                "(self::a|self::b)/c",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(selection))])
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
fn selected_b26_attribute_absence_iteration() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |selection| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            let compiled = selected(&[(PRINCIPAL, &sheet("a[not(@*)]"))]).unwrap();
            for (xml, expected) in [
                (
                    "<r xmlns:p='urn:p'><a>A</a><a x=''>B</a><a p:x='x'>C</a><a xmlns:q='urn:q'>D</a><p:a>wrong</p:a></r>",
                    "1/2:A;2/2:D;!r",
                ),
                ("<r><a xml:lang='en'>B</a></r>", "!r"),
                ("<r><a>A</a></r>", "1/1:A;!r"),
                ("<r/>", "!r"),
            ] {
                let source = super::super::source_numbers::input(xml);
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
            }
            for selection in [
                "a[not(@x)]",
                "a[not(@*)]/b",
                "*[not(@*)]",
                "a[not(@*) and @x]",
                "a[not(@*)][1]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(selection))])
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
fn selected_b26_descendant_string_iteration() {
    let source = super::super::source_numbers::input(
        "<r> <a id='A'>target</a><a id='B'><b>target</b><c>other</c></a><a id='C'><b>tar<!--ignore--><?pi ignore?><c>get</c></b></a><a id='D'><b>other</b></a><a id='E'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (predicate, expected) in [
                ("descendant::*='target'", "1/2:B;2/2:C;!r"),
                ("'target'=descendant::*", "1/2:B;2/2:C;!r"),
                ("descendant::*!='target'", "1/3:B;2/3:C;3/3:D;!r"),
                ("'target'!=descendant::*", "1/3:B;2/3:C;3/3:D;!r"),
                ("descendant::*='absent'", "!r"),
            ] {
                let compiled =
                    iteration_program(version, strip, &format!("a[{predicate}]")).unwrap();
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
                for at in [0, 2] {
                    let error = execute(
                        &compiled,
                        &source,
                        "iteration-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, at),
                    )
                    .unwrap_err();
                    assert!(error.contains("FXCT0001"), "{error}");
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
                "a[descendant::b='target']",
                "a[descendant::*=3]",
                "a[descendant::*=$v]",
                "a[descendant::*='target' or @x]",
                "a[descendant::*='target']/b",
                "*[descendant::*='target']",
            ] {
                assert_eq!(
                    iteration_program(version, strip, excluded)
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
fn selected_b27_child_integer_iteration() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='A'><b>bad</b><b>9</b></a><a id='B'><b>0<!--x--><?pi x?><c>9</c></b></a><a id='C'>9</a><a id='D'><p:b>9</p:b></a><a id='E'><b>+9</b></a><a id='F'><b>-2</b></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("a[*=9]", "1/3:A;2/3:B;3/3:D;!r"),
                ("a[9=*]", "1/3:A;2/3:B;3/3:D;!r"),
                ("a[b=9]", "1/2:A;2/2:B;!r"),
                ("a[9=b]", "1/2:A;2/2:B;!r"),
                ("a[*=-2]", "1/1:F;!r"),
                ("a[b=99]", "!r"),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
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
                for at in [0, 2] {
                    let error = execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, at),
                    )
                    .unwrap_err();
                    assert!(error.contains("FXCT0001"), "{error}");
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
            for selection in [
                "a[*!=9]",
                "a[*=9.5]",
                "a[*=+9]",
                "a[*=2147483648]",
                "a[p:b=9]",
                "a[@b=9]",
                "a[*=9]/b",
                "*[b=9]",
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

#[path = "iteration_predicate_tests/attribute_boolean_tests.rs"]
mod attribute_boolean_tests;

#[path = "iteration_predicate_tests/name_tests.rs"]
mod name_tests;

#[path = "iteration_predicate_tests/descendant_tests.rs"]
mod descendant_tests;

#[path = "iteration_predicate_tests/conditional_tests.rs"]
mod conditional_tests;
