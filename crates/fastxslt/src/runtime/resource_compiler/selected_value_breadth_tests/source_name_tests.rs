//! Selected name introspection over bounded source attribute paths.
use super::*;

#[test]
fn selected_b17_child_attribute_names() {
    let input = Document::from_parsed(
        parse_document(
            "urn:attribute-names",
            b"<r><a at1='first'/><a at1='second'/><b xmlns='urn:default' at1='plain'/></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("name(r/a/@at1)", "at1"),
            ("local-name(r/a/@at1)", "at1"),
            ("namespace-uri(r/a/@at1)", ""),
            ("name(r/missing/@at1)", ""),
            ("local-name(r/a/@missing)", ""),
            ("namespace-uri(r/missing/@at1)", ""),
            ("name(r/b/@at1)", ""),
        ] {
            let compiled = program(version, expression).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &input, "names", &mut measured).unwrap(),
                expected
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
            "name(r/@*)",
            "name(r/a[1]/@at1)",
            "name(/r/a/@at1)",
            "name(r/a/@p:at1)",
            "name($v)",
            "namespace-uri(r/namespace::*)",
        ] {
            let error = program(version, expression).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b17_child_attribute_counts() {
    let input = Document::from_parsed(
        parse_document(
            "urn:attribute-counts",
            b"<r xmlns:p='urn:p'><a x='1' p:x='2'/><a y='3'/><empty/></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("count(r/a/@*)", "3"),
            ("count(r/a/attribute::*)", "3"),
            ("count(r/empty/@*)", "0"),
            ("count(r/missing/attribute::*)", "0"),
        ] {
            let compiled = program(version, expression).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &input, "count", &mut measured).unwrap(),
                expected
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
            "count(@*)",
            "count(/r/a/@*)",
            "count(r/a[1]/@*)",
            "count(r/p:a/@*)",
            "count($v/@*)",
            "count(r/namespace::*)",
        ] {
            let error = program(version, expression).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b18_descendant_comment_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for (bytes, expected) in [
            (
                b"<!--top--><r><!--one--><a><!--two--></a><?pi x?>text</r>".as_slice(),
                "3",
            ),
            (b"<r/>".as_slice(), "0"),
        ] {
            let input = Document::from_parsed(
                parse_document(
                    "urn:comments",
                    bytes,
                    super::super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            let compiled = program(version, "count(.//comment())").unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &input, "comments", &mut measured).unwrap(),
                expected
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
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="count(.//comment())"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let scoped = selected(&[(PRINCIPAL, &xml)]).unwrap();
            assert_eq!(
                execute(
                    &scoped,
                    &input,
                    "element",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                if expected == "3" { "2" } else { "0" }
            );
        }
        for expression in [
            "count(//comment())",
            "count(.//comment()[1])",
            "count(r//comment())",
            "count(.//processing-instruction())",
            "count($v//comment())",
        ] {
            let error = program(version, expression).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b18_first_preceding_attribute() {
    let input = Document::from_parsed(
        parse_document(
            "urn:preceding-attributes",
            b"<r><a k='first'/><a k='second'/><box><a k='nested'/></box><m/></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("preceding::a[1]/@k", "nested"),
            ("(preceding::a)[1]/@k", "first"),
            ("preceding-sibling::a[1]/@k", "second"),
            ("(preceding-sibling::a)[1]/@k", "first"),
            ("preceding::missing[1]/@k", ""),
            ("preceding::a[1]/@missing", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &input, "preceding-attributes", &mut measured).unwrap(),
                expected,
                "{version} {expression}"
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
            "preceding::a[2]/@k",
            "preceding::*[1]/@k",
            "preceding::p:a[1]/@k",
            "preceding::a[1]/@*",
            "following::a[1]/@k",
            "(preceding::a)[1]/@k/x",
        ] {
            let error = program(version, expression).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}
