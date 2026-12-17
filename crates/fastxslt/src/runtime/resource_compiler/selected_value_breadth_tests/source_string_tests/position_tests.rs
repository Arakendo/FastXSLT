//! Positional source selection and controlled first-node conversion.
use super::*;

#[test]
fn selected_b15_named_child_position() {
    let input = Document::from_parsed(parse_document("urn:b15-position", b"<r><a>one</a><b>other</b><p:a xmlns:p='urn:p'>wrong</p:a><a>t<b>w</b>o</a><a>three</a></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a[1]", "one"),
            ("a[2]", "two"),
            ("a[1+1]", "two"),
            ("a[position()=3]", "three"),
            ("a[0]", ""),
            ("a[4294967295]", ""),
        ] {
            let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "positions",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    excluded(&[
        "a[-1]",
        "a[1.0]",
        "a[4294967296]",
        "a[1][1]",
        "a[last()]",
        "a[1=position()]",
        "r/a[1]",
        "node()[1]",
        "@*[1]",
    ]);
    source_controls_in(
        "r[1]",
        "onetwo",
        &[WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode],
    );
}

#[test]
fn selected_b15_text_position() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b15-text",
            b"<r>first<!--c-->second<?p x?>third<a/>fourth</r>",
            super::super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("text()[1]", "first"),
            ("text()[position()=3]", "third"),
            ("text()[4]", "fourth"),
            ("text()[0]", ""),
            ("text()[5]", ""),
        ] {
            let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "texts",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            if expression == "text()[1]" {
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
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = 0;
                assert!(
                    execute(
                        &compiled,
                        &input,
                        "budget",
                        &mut InvocationControl::new(CancellationToken::new(), limits)
                    )
                    .unwrap_err()
                    .contains("FXCT0002")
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
    excluded(&[
        "node()[1]",
        "comment()[1]",
        "text()[1][1]",
        "r/text()[1]",
        "text()[last()]",
    ]);
    let whitespace = Document::from_parsed(
        parse_document(
            "urn:b15-white",
            b"<r>  <a/>kept<b/>tail</r>",
            super::super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (strip, expected) in [("", "  "), (r#"<xsl:strip-space elements="*"/>"#, "kept")] {
        let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="text()[1]"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &whitespace,
                "view",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn selected_b15_wildcard_position() {
    let input = Document::from_parsed(parse_document("urn:b15-wildcard", b"<r attr='wrong'>text<a>one</a><!--c--><p:b xmlns:p='urn:p'>two</p:b><?p x?><c>th<b>ree</b></c></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("*[1]", "one"),
            ("*[2]", "two"),
            ("*[position()=3]", "three"),
            ("*[0]", ""),
            ("*[4]", ""),
        ] {
            let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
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
    excluded(&[
        "@*[1]",
        "p:*[1]",
        "*[last()-1]",
        "*[@a][1]",
        "*[1]/a",
        "r/*[1]",
    ]);
    source_controls_in(
        "*[1]",
        "onetwo",
        &[WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode],
    );
}

#[test]
fn selected_b20_last_child_value() {
    for version in ["1.0", "2.0", "3.0"] {
        for expression in ["*[last()]", "*[last()=position()]", "*[position()=last()]"] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            for (input, expected) in [
                ("<r/>", "|r"),
                ("<r>text<!--c--><?p x?><a>one</a>tail</r>", "one|r"),
                (
                    "<r><a>first</a><b xmlns='urn:b'>last</b>tail<!--c--></r>",
                    "last|r",
                ),
            ] {
                let source = Document::from_parsed(
                    parse_document(
                        "urn:last-child",
                        input.as_bytes(),
                        super::super::super::super::super::XML_LIMITS,
                    )
                    .unwrap(),
                )
                .unwrap();
                let mut measured = InvocationControl::unbounded();
                assert_eq!(
                    execute(&compiled, &source, "last", &mut measured).unwrap(),
                    expected
                );
                let used = measured.consumed(WorkDomain::XPathNodeVisit);
                assert!(used > 0);
                for limit in [used - 1, used] {
                    let mut limits = WorkLimits::unbounded();
                    limits.xpath_node_visits = limit;
                    let result = execute(
                        &compiled,
                        &source,
                        "limit",
                        &mut InvocationControl::new(CancellationToken::new(), limits),
                    );
                    if limit == used {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        assert!(result.unwrap_err().contains("FXCT0002"));
                    }
                }
                let token = CancellationToken::new();
                token.cancel();
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::new(token, WorkLimits::unbounded())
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
        for expression in ["a[last()]", "text()[last()]", "*[last()-1]", "*[last()]/a"] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b21_filtered_child_positions() {
    let input = Document::from_parsed(parse_document("urn:filtered-position", b"<r><a><num>skip</num></a><b test=''><num>first</num><num>later</num></b><c xmlns:p='urn:p' p:test='x'><num>skip-ns</num></c><d test='false'><num>second</num></d><e test='1'><num>third</num></e></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (n, expected) in [
            (0, ""),
            (1, "first"),
            (2, "second"),
            (3, "third"),
            (4, ""),
            (u32::MAX, ""),
        ] {
            for position in [n.to_string(), format!("position()={n}")] {
                let expression = format!("*[@test][{position}]/num");
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                let mut measured = InvocationControl::unbounded();
                assert_eq!(
                    execute(&compiled, &input, "filtered", &mut measured).unwrap(),
                    expected,
                    "{expression}"
                );
                let used = measured.consumed(WorkDomain::XPathNodeVisit);
                assert!(used > 0);
                for limit in [used - 1, used] {
                    let mut limits = WorkLimits::unbounded();
                    limits.xpath_node_visits = limit;
                    let result = execute(
                        &compiled,
                        &input,
                        "limit",
                        &mut InvocationControl::new(CancellationToken::new(), limits),
                    );
                    if limit == used {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        assert!(result.unwrap_err().contains("FXCT0002"));
                    }
                }
                let token = CancellationToken::new();
                token.cancel();
                assert!(
                    execute(
                        &compiled,
                        &input,
                        "cancel",
                        &mut InvocationControl::new(token, WorkLimits::unbounded())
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
        for expr in [
            "*[@test and position()=1]/num",
            "*[@p:test][1]/num",
            "*[@test][1]/p:num",
            "*[@test][last()]/num",
            "*[@test][1]/num/x",
            "*[@test='x'][1]/num",
            "*[@test][1.0]/num",
        ] {
            assert_eq!(
                program(version, expr).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b21_combined_child_positions() {
    let input = Document::from_parsed(parse_document("urn:combined-position", b"<r><a>skip</a><b test=''>first</b><c xmlns:p='urn:p' p:test='x'>skip-ns</c><d test='false'>second</d><e test='1'>third</e></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (n, expected) in [
            (0, ""),
            (1, ""),
            (2, "first"),
            (3, ""),
            (4, "second"),
            (5, "third"),
            (99, ""),
        ] {
            let expression = format!("*[@test and position()={n}]");
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &input, "combined", &mut measured).unwrap(),
                expected,
                "{expression}"
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &input,
                    "limit",
                    &mut InvocationControl::new(CancellationToken::new(), limits),
                );
                if limit == used {
                    assert_eq!(result.unwrap(), expected);
                } else {
                    assert!(result.unwrap_err().contains("FXCT0002"));
                }
            }
            let token = CancellationToken::new();
            token.cancel();
            assert!(
                execute(
                    &compiled,
                    &input,
                    "cancel",
                    &mut InvocationControl::new(token, WorkLimits::unbounded())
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
        for expression in [
            "*[position()=1 and @test]",
            "*[@test or position()=1]",
            "*[@test and position()=1]/num",
            "*[@test and position()=1][1]",
            "*[@p:test and position()=1]",
            "*[@test and position()=1+1]",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b24_named_child_terminal_last() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            let whitespace = if strip {
                r#"<xsl:strip-space elements="*"/>"#
            } else {
                ""
            };
            for (terminal, expected) in [
                ("*", "Dtail"),
                ("child::*", "Dtail"),
                ("descendant::*", "D"),
                ("child::node()", if strip { "LAST" } else { " " }),
                ("child::text()", if strip { "after" } else { " " }),
                ("child::comment()", "LAST"),
            ] {
                let expression = format!("a/{terminal}[last()]");
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{whitespace}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                for (input, value) in [
                    ("<r/>", ""),
                    (
                        "<r xmlns:p='urn:p'><a>first<x>X</x>tail<!--C--><?p P?><last><deep>D</deep>tail</last>after<!--LAST--> </a><a><z>Z</z>second<!--SECOND--></a><p:a><z>wrong</z></p:a></r>",
                        expected,
                    ),
                ] {
                    let source = Document::from_parsed(
                        parse_document(
                            "urn:b24-terminal-last",
                            input.as_bytes(),
                            super::super::super::super::super::XML_LIMITS,
                        )
                        .unwrap(),
                    )
                    .unwrap();
                    let expected = format!("{value}|r");
                    let mut measured = InvocationControl::unbounded();
                    assert_eq!(
                        execute(&compiled, &source, "last", &mut measured).unwrap(),
                        expected,
                        "{expression}, strip={strip}"
                    );
                    let used = measured.consumed(WorkDomain::XPathNodeVisit);
                    assert!(used > 0);
                    for limit in [used - 1, used] {
                        let mut limits = WorkLimits::unbounded();
                        limits.xpath_node_visits = limit;
                        let result = execute(
                            &compiled,
                            &source,
                            "limit",
                            &mut InvocationControl::new(CancellationToken::new(), limits),
                        );
                        if limit == used {
                            assert_eq!(result.unwrap(), expected);
                        } else {
                            assert!(result.unwrap_err().contains("FXCT0002"));
                        }
                    }
                    let token = CancellationToken::new();
                    token.cancel();
                    assert!(
                        execute(
                            &compiled,
                            &source,
                            "cancel",
                            &mut InvocationControl::new(token, WorkLimits::unbounded())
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
        }
    }
    excluded(&[
        "a/x[last()]",
        "a/*[last()-1]",
        "a/*[last()]/x",
        "a/child::processing-instruction()[last()]",
        "a/@*[last()]",
        "p:a/*[last()]",
        "a/b/*[last()]",
    ]);
}

#[test]
fn selected_b24_ancestor_attribute_first() {
    let input=Document::from_parsed(parse_document("urn:b24-ancestor-attribute",b"<r v='root' empty=''><a v='near' empty='near'><b v='self'/><c xmlns:p='urn:p' p:v='wrong'/></a></r>",super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (focus, attribute, nearest, outermost) in [
                ("r/a/b", "v", "self", "root"),
                ("r/a/c", "v", "near", "root"),
                ("r/a/b", "empty", "near", ""),
                ("r/a/b", "missing", "", ""),
            ] {
                for (axis, value) in [
                    ("ancestor-or-self::*", nearest),
                    ("(ancestor-or-self::*)", outermost),
                ] {
                    let expression = format!("{axis}[@{attribute}][1]/@{attribute}");
                    let xml = format!(
                        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:value-of select="{expression}"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                    );
                    let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                    let expected = format!("{value}|{}", focus.rsplit('/').next().unwrap());
                    let mut measured = InvocationControl::unbounded();
                    assert_eq!(
                        execute(&compiled, &input, "first", &mut measured).unwrap(),
                        expected,
                        "{expression} {focus}"
                    );
                    let used = measured.consumed(WorkDomain::XPathNodeVisit);
                    assert!(used > 0);
                    for limit in [used - 1, used] {
                        let mut limits = WorkLimits::unbounded();
                        limits.xpath_node_visits = limit;
                        let result = execute(
                            &compiled,
                            &input,
                            "limit",
                            &mut InvocationControl::new(CancellationToken::new(), limits),
                        );
                        if limit == used {
                            assert_eq!(result.unwrap(), expected);
                        } else {
                            assert!(result.unwrap_err().contains("FXCT0002"));
                        }
                    }
                    let mut cancelled = InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0);
                    assert!(
                        execute(&compiled, &input, "cancel", &mut cancelled)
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
    }
    excluded(&[
        "ancestor-or-self::*[@v][2]/@v",
        "ancestor::*[@v][1]/@v",
        "ancestor-or-self::*[@v][1]/@other",
        "ancestor-or-self::*[@p:v][1]/@p:v",
        "(ancestor-or-self::*)[@v][1]/@v/x",
    ]);
}

#[test]
fn selected_b24_axis_attribute_last() {
    let input=Document::from_parsed(parse_document("urn:b24-axis-last",b"<r v='root' xmlns:p='urn:p'> <a v='near'><b v='self'><p:c v='last'/><d p:v='wrong'/></b></a><z v='outside'/></r>",super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (axis, step, axis_last, whole) in [
                ("descendant-or-self::*", "self", "", "last"),
                ("ancestor-or-self::*", "root", "root", "self"),
            ] {
                for attribute in ["v", "missing"] {
                    for (expression, value) in [
                        (format!("{axis}/@{attribute}[last()]"), step),
                        (format!("{axis}[last()]/@{attribute}"), axis_last),
                        (format!("({axis}/@{attribute})[last()]"), whole),
                        (format!("({axis})/@{attribute}[last()]"), step),
                    ] {
                        let xml = format!(
                            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/a/b"><xsl:value-of select="{expression}"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                        );
                        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                        let expected =
                            format!("{}|b", if attribute == "missing" { "" } else { value });
                        let mut measured = InvocationControl::unbounded();
                        assert_eq!(
                            execute(&compiled, &input, "last", &mut measured).unwrap(),
                            expected,
                            "{expression}"
                        );
                        let used = measured.consumed(WorkDomain::XPathNodeVisit);
                        assert!(used > 0);
                        for limit in [used - 1, used] {
                            let mut limits = WorkLimits::unbounded();
                            limits.xpath_node_visits = limit;
                            let result = execute(
                                &compiled,
                                &input,
                                "limit",
                                &mut InvocationControl::new(CancellationToken::new(), limits),
                            );
                            if limit == used {
                                assert_eq!(result.unwrap(), expected);
                            } else {
                                assert!(result.unwrap_err().contains("FXCT0002"));
                            }
                        }
                        let mut cancelled = InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0);
                        assert!(
                            execute(&compiled, &input, "cancel", &mut cancelled)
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
        }
    }
    excluded(&[
        "(ancestor::*|self::*|child::*)/@v[last()]",
        "descendant-or-self::*/@v[1]",
        "descendant-or-self::*/@p:v[last()]",
        "descendant-or-self::*/@*[last()]",
        "(descendant-or-self::*/@v)[last()]/x",
    ]);
}

#[test]
fn selected_b24_ancestor_self_union_attribute_last() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b24-union-attribute",
            b"<r v='root'><a v='near'><b v='self'/><c xmlns:p='urn:p' p:v='wrong'/></a></r>",
            super::super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (focus, last) in [("r/a/b", "self"), ("r/a/c", "near")] {
                for attribute in ["v", "missing"] {
                    for (expression, value) in [
                        (
                            format!("(ancestor::*|self::*)/@{attribute}[last()]"),
                            "root",
                        ),
                        (
                            format!("((ancestor::*|self::*)/@{attribute})[last()]"),
                            last,
                        ),
                    ] {
                        let xml = format!(
                            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:value-of select="{expression}"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                        );
                        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                        let expected = format!(
                            "{}|{}",
                            if attribute == "missing" { "" } else { value },
                            focus.rsplit('/').next().unwrap()
                        );
                        let mut measured = InvocationControl::unbounded();
                        assert_eq!(
                            execute(&compiled, &input, "union", &mut measured).unwrap(),
                            expected,
                            "{expression}"
                        );
                        let used = measured.consumed(WorkDomain::XPathNodeVisit);
                        assert!(used > 0);
                        for limit in [used - 1, used] {
                            let mut limits = WorkLimits::unbounded();
                            limits.xpath_node_visits = limit;
                            let result = execute(
                                &compiled,
                                &input,
                                "limit",
                                &mut InvocationControl::new(CancellationToken::new(), limits),
                            );
                            if limit == used {
                                assert_eq!(result.unwrap(), expected);
                            } else {
                                assert!(result.unwrap_err().contains("FXCT0002"));
                            }
                        }
                        let mut cancelled = InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0);
                        assert!(
                            execute(&compiled, &input, "cancel", &mut cancelled)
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
        }
    }
    excluded(&[
        "(self::*|ancestor::*)/@v[last()]",
        "(ancestor::*|self::*|child::*)/@v[last()]",
        "(ancestor::*|self::*)/@v[1]",
        "(ancestor::*|self::*)/@p:v[last()]",
        "((ancestor::*|self::*)/@v)[last()]/x",
    ]);
}

#[test]
fn selected_b25_ancestor_position_text() {
    let input = super::super::source_numbers::input(
        "<r>root<g>parent<f>first<b>nested</b>last</f></g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/g/f"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (position, expected) in [
                (1, "first"),
                (2, "parent"),
                (3, "root"),
                (4, ""),
                (1024, ""),
            ] {
                let expr = format!("ancestor-or-self::*[{position}]/text()");
                let compiled = selected(&[(PRINCIPAL, &sheet(&expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "ancestor-position",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            let whitespace = super::super::source_numbers::input("<r><g><f> <b/>last</f></g></r>");
            let compiled =
                selected(&[(PRINCIPAL, &sheet("ancestor-or-self::*[1]/text()"))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &whitespace,
                    "view",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                if strip.is_empty() { " " } else { "last" }
            );
            for excluded in [
                "ancestor-or-self::*[0]/text()",
                "ancestor-or-self::*[1025]/text()",
                "ancestor-or-self::*[-1]/text()",
                "ancestor-or-self::*[1.5]/text()",
                "ancestor-or-self::*[$n]/text()",
                "ancestor-or-self::*[1]/node()",
                "ancestor-or-self::g[1]/text()",
                "ancestor::*[1]/text()",
                "(ancestor-or-self::*)[1]/text()",
                "ancestor-or-self::*[1][1]/text()",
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
fn selected_b25_preceding_last_name() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//center"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            let compiled = selected(&[(PRINCIPAL, &sheet("name(preceding::*[last()])"))]).unwrap();
            for (xml, expected) in [
                (
                    "<r> <first><nested/></first><near/><parent><center/></parent></r>",
                    "first",
                ),
                ("<r><parent><center/></parent></r>", ""),
                (
                    "<r xmlns:p='urn:p'><p:first/><near/><center/></r>",
                    "p:first",
                ),
                (
                    "<r><!--comment--><?pi data?><center><child/></center></r>",
                    "",
                ),
            ] {
                let input = super::super::source_numbers::input(xml);
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "preceding-name",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for excluded in [
                "name(preceding::*[1])",
                "name(preceding-sibling::*[last()-1])",
                "name(preceding::node()[last()])",
                "name(preceding::a[last()])",
                "name((preceding::*)[last()])",
                "local-name(preceding::*[last()])",
                "name(preceding::*[last()]/a)",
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
fn selected_b28_root_descendant_indexed_value() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <group><p:TEXT>wrong</p:TEXT><TEXT>zero</TEXT></group><group><TEXT>one</TEXT><TEXT>two</TEXT></group><group><TEXT>three</TEXT><TEXT>four</TEXT><TEXT>five</TEXT></group></r>",
    );
    let program = |version: &str, strip: &str, expression: &str| {
        selected(&[(
            PRINCIPAL,
            &format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">!<xsl:value-of select="{expression}"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            ),
        )])
    };
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (index, expected) in [
                (0, "!|r"),
                (1, "!zero|r"),
                (2, "!two|r"),
                (3, "!five|r"),
                (128, "!|r"),
            ] {
                let compiled = program(version, strip, &format!("//TEXT[{index}]")).unwrap();
                let domains: &[WorkDomain] = if matches!(index, 0 | 128) {
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode]
                } else {
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ]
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
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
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
            let empty_first = super::super::source_numbers::input(
                "<r><g><TEXT>first</TEXT><TEXT/></g><g><TEXT>later</TEXT><TEXT>must-not-use</TEXT></g></r>",
            );
            let compiled = program(version, strip, "//TEXT[2]").unwrap();
            super::super::source_arithmetic::measured_controls(
                &compiled,
                &empty_first,
                "!|r",
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XdmStringValueNode,
                    WorkDomain::ResultNode,
                ],
            );
            for expression in [
                "//*[1]",
                "//p:TEXT[1]",
                "(//TEXT)[1]",
                "//TEXT[129]",
                "//TEXT[-1]",
                "//TEXT[+1]",
                "//TEXT[1.0]",
                "//TEXT[$v]",
                "//TEXT[1]/a",
                "//TEXT[1][1]",
            ] {
                assert_eq!(
                    program(version, strip, expression).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expression}"
                );
            }
        }
    }
}

#[test]
fn selected_first_child_kind_per_named_descendant() {
    let source = super::super::source_numbers::input(
        "<r><g><g><!--inner-->i<!--skip-->j</g><!--outer--> <!--skip-->o</g><g xmlns='urn:other'><!--wrong-->w</g><g><!--last-->l</g><g/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (strip, middle) in [("", " "), ("<xsl:strip-space elements='*'/>", "o")] {
            let style = format!(
                r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//g/text()[1]"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>|<xsl:for-each select="//g/comment()[1]"><xsl:value-of select="."/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let program = selected(&[(PRINCIPAL, &style)]).unwrap();
            super::super::source_arithmetic::measured_controls(
                &program,
                &source,
                &format!("1/3:i;2/3:{middle};3/3:l;|inner;outer;last;"),
                &[WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode],
            );
            for other in ["(//g/text())[1]", "//g/text()[2]", "//g/text()[1]/.."] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("//g/text()[1]", other))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{other}"
                );
            }
        }
    }
}

#[test]
fn selected_b40_reverse_axis_last_reaches_the_root_from_each_focus() {
    let source = super::super::source_numbers::input("<r> <a><a/></a><middle> <a/></middle></r>");
    let outer = "generate-id(ancestor-or-self::node()[last()])";
    let root = "generate-id(/)";
    for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
        let sheet = |test: &str| {
            format!(
                r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
            {strip}<xsl:output method="text"/>
            <xsl:template match="/"><xsl:for-each select="//a"><xsl:if test="{test}">hit</xsl:if><xsl:text>|</xsl:text></xsl:for-each></xsl:template>
        </xsl:stylesheet>"#
            )
        };
        for test in [format!("{outer}={root}"), format!("{root} = {outer}")] {
            let xml = sheet(&test);
            for profile in [true, false] {
                super::super::source_arithmetic::measured_controls(
                    &compiler_program(&xml, profile),
                    &source,
                    "hit|hit|hit|",
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
                );
            }
        }
        let nearest = sheet(&format!("{outer}={root}")).replace("[last()]", "[1]");
        assert_eq!(
            execute(
                &compiler_program(&nearest, false),
                &source,
                "nearest",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "|||"
        );
        let xml = sheet(&format!("{outer}={root}"));
        for excluded in [
            nearest,
            xml.replace("1.0", "2.0"),
            xml.replace("ancestor-or-self", "ancestor"),
            xml.replace(root, "generate-id(.)"),
            xml.replace("])=", "])!="),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b40_grouped_descendants_restart_child_positions_per_parent() {
    let source = super::super::source_numbers::input(
        "<r xmlns:q='urn:other'><n>out</n><n>skip</n><book><n>A</n><s><n>B</n><n>C</n></s><q:n>skip</q:n><n>D</n></book><book><n>E</n><n>F</n></book></r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">
        <xsl:for-each select="(child::book/descendant-or-self::node())/n[2]"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>
        </xsl:for-each></xsl:template></xsl:stylesheet>"#;
    for profile in [false, true] {
        for (index, expected) in [
            ("2", "1/3:C;2/3:D;3/3:F;"),
            ("1", "1/3:A;2/3:B;3/3:E;"),
            ("0", ""),
            ("128", ""),
        ] {
            let program = compiler_program(&sheet.replace("[2]", &format!("[{index}]")), profile);
            super::super::source_arithmetic::measured_controls(
                &program,
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit],
            );
        }
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("[2]", "[129]"),
        sheet.replace("[2]", "[last()]"),
        sheet.replace("book", "*"),
        sheet.replace("/n[", "/q:n["),
        sheet.replace(r#"[2]">"#, r#"[2]"><xsl:sort select="."/>"#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b40_ancestor_union_last_filters_combined_document_order() {
    let source = super::super::source_numbers::input(
        "<r><a><b><a id='inner'><hit/></a></b></a><b id='second'><hit/></b><hit/></r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//hit">
        <xsl:for-each select="(ancestor::a|ancestor::b)[last()]"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/></xsl:for-each>|<xsl:value-of select="name()"/>;</xsl:for-each>
        </xsl:template></xsl:stylesheet>"#;
    let pair = "ancestor::a|ancestor::b";
    for arms in [
        pair,
        "ancestor::b | ancestor::a",
        "ancestor::a|ancestor::b|ancestor::a",
    ] {
        for profile in [false, true] {
            let program = compiler_program(&sheet.replace(pair, arms), profile);
            super::super::source_arithmetic::measured_controls(
                &program,
                &source,
                "1/1:inner|hit;1/1:second|hit;|hit;",
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte],
            );
        }
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace(pair, &["ancestor::a"; 9].join("|")),
        sheet.replace(pair, "ancestor::a[last()]|ancestor::b"),
        sheet.replace(pair, "ancestor::*|ancestor::b"),
        sheet.replace("[last()]", "[2]"),
        sheet.replace(r#"[last()]">"#, r#"[last()]"><xsl:sort select="."/>"#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}
