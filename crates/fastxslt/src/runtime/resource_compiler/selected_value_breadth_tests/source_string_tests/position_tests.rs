//! Positional source selection and controlled first-node conversion.
use super::*;

#[test]
fn selected_b15_named_child_position() {
    let input = Document::from_parsed(parse_document("urn:b15-position", b"<r><a>one</a><b>other</b><p:a xmlns:p='urn:p'>wrong</p:a><a>t<b>w</b>o</a><a>three</a></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a[1]", "one"),
            ("a[2]", "two"),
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
        "a[1+1]",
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
