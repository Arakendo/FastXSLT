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

#[test]
fn selected_b24_context_expanded_names() {
    let input = Document::from_parsed(parse_document("urn:b24:names", b"<r xmlns:p='urn:p' a='attr'>text<!--comment--><?go data?><p:x/><d xmlns='urn:d'/><y/></r>", super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selector, expected) in [
            ("node()", "[|];[|];[|go];[urn:p|x];[urn:d|d];[|y];|r"),
            ("//r/@a", "[|a];|r"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="{selector}">[<xsl:value-of select="namespace-uri()"/>|<xsl:value-of select="local-name()"/>];</xsl:for-each>|<xsl:value-of select="local-name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "context-names",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &input, "measure", &mut measured).unwrap(),
                expected
            );
            for domain in [WorkDomain::XPathNodeVisit, WorkDomain::ResultNode] {
                let used = measured.consumed(domain);
                assert!(used > 0);
                for limit in [used - 1, used] {
                    let mut limits = WorkLimits::unbounded();
                    match domain {
                        WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                        WorkDomain::ResultNode => limits.result_nodes = limit,
                        _ => unreachable!(),
                    }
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
        for expression in ["namespace-uri()", "local-name()"] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "document",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                ""
            );
        }
        for excluded in [
            "namespace-uri(namespace::*)",
            "local-name(namespace::*[2])",
            "name(namespace::*[last()])",
            "namespace-uri(namespace::*[1])",
            "namespace-uri('x')",
        ] {
            assert_eq!(
                program(version, excluded).unwrap_err().category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b24_forward_path_name() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b24-forward-name",
            b"<r xmlns:p='urn:p'> <a><b/><p:b/></a><a><c/></a></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            let whitespace = if strip {
                r#"<xsl:strip-space elements="*"/>"#
            } else {
                ""
            };
            for (path, expected) in [
                ("/descendant-or-self::r", "r"),
                ("/descendant::b", "b"),
                ("self::node()/descendant-or-self::r", "r"),
                ("self::node()/descendant::b", "b"),
                ("descendant-or-self::r/child::a", "a"),
                ("descendant::node()/child::node()", "b"),
                (
                    "descendant-or-self::node()/child::node()",
                    if strip { "a" } else { "" },
                ),
                ("descendant-or-self::node()/descendant-or-self::node()", "r"),
                (
                    "descendant::node()/descendant-or-self::node()",
                    if strip { "a" } else { "" },
                ),
                ("descendant::a/child::b", "b"),
                ("descendant::missing", ""),
                ("self::node()/child::a/child::c", "c"),
                ("/child::r/child::a/child::b", "b"),
                ("self::r", "r"),
                ("self::missing", ""),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{whitespace}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="name({path})"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                let expected = format!("{expected}|r");
                let mut measured = InvocationControl::unbounded();
                assert_eq!(
                    execute(&compiled, &input, "names", &mut measured).unwrap(),
                    expected,
                    "{path}"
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

#[test]
fn selected_b24_forward_path_name_boundaries() {
    for version in ["1.0", "2.0", "3.0"] {
        for expression in [
            "name(child::a/child::b/child::c/child::d)",
            "name(descendant::a[1])",
            "name(ancestor::a)",
            "name(descendant::p:a)",
            "name(descendant::*)",
            "local-name(descendant::a)",
            "name(child::a/@x)",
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
fn b24_c03_legacy_generate_id_cardinality_preflight() {
    let source = super::source_numbers::input("<r><a/><a/><b/></r>");
    let expression = "generate-id(r/a)=generate-id(r/a)";
    let modern = super::source_numbers::ordinary("3.0", expression, false);
    let modern_result = execute(
        &modern,
        &source,
        "modern",
        &mut InvocationControl::unbounded(),
    );
    assert!(modern_result.unwrap_err().contains("XPTY0004"));
    let legacy = super::source_numbers::ordinary("1.0", expression, false);
    let legacy_result = execute(
        &legacy,
        &source,
        "legacy",
        &mut InvocationControl::unbounded(),
    );
    eprintln!("B24-C03 ordinary legacy expected=true actual={legacy_result:?}");
    assert_eq!(
        legacy_result.as_deref(),
        Ok("true"),
        "XSLT 1.0 generate-id selects the first node in document order"
    );
}

#[test]
fn b24_c03_identity_consumers_and_controls() {
    let source = super::source_numbers::input("<r> <a/><a/><b/> </r>");
    let baseline_id = execute(
        &super::source_numbers::ordinary("1.0", "generate-id(r/a[1])", false),
        &source,
        "first",
        &mut InvocationControl::unbounded(),
    )
    .unwrap();
    for strip in [false, true] {
        for (expression, expected) in [
            ("generate-id(r/a)", baseline_id.as_str()),
            ("generate-id(r/missing)", ""),
            ("generate-id(r/a)=generate-id(r/a[1])", "true"),
            ("generate-id(r/a)=generate-id(r/b)", "false"),
            ("generate-id(r/missing)=generate-id(r/absent)", "true"),
        ] {
            let compiled = super::source_numbers::ordinary("1.0", expression, strip);
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "measure", &mut measured).unwrap(),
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
        let modern = super::source_numbers::ordinary("3.0", "generate-id(r/a)", strip);
        let failure = execute(
            &modern,
            &source,
            "modern",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(
            failure.contains("XPTY0004")
                && failure.contains("urn:b16-c01:style")
                && failure.contains("modern")
        );
    }
}

#[test]
fn b24_c03_boolean_identity_policy() {
    let source = super::source_numbers::input("<r> <a/><a/><b/> </r>");
    for version in ["1.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:if test="generate-id(r/a)=generate-id(r/a[1])"><xsl:text>same</xsl:text></xsl:if><xsl:if test="generate-id(r/a)=generate-id(r/b)"><xsl:text>wrong</xsl:text></xsl:if></xsl:template></xsl:stylesheet>"#
            );
            let style = super::source_numbers::input(&xml);
            let compiled = compile_stylesheet(&style).unwrap();
            let result = execute(
                &compiled,
                &source,
                "boolean",
                &mut InvocationControl::unbounded(),
            );
            if version == "1.0" {
                assert_eq!(result.unwrap(), "same");
            } else {
                assert!(result.unwrap_err().contains("XPTY0004"));
            }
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
        }
    }
}

#[test]
fn selected_b24_named_child_identity_equality() {
    let input = super::source_numbers::input(
        "<r> <a>same</a><a>other</a><b>same</b><p:c xmlns:p='urn:p'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("generate-id(a)=generate-id(a)", "true"),
                ("generate-id(a)=generate-id(b)", "false"),
                ("generate-id(missing)=generate-id(absent)", "true"),
                ("generate-id(a)=generate-id(missing)", "false"),
                ("generate-id(c)=generate-id(missing)", "true"),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                let mut measured = InvocationControl::unbounded();
                assert_eq!(
                    execute(&compiled, &input, "identity", &mut measured).unwrap(),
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
                        "budget",
                        &mut InvocationControl::new(CancellationToken::new(), limits),
                    );
                    if limit == used {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        assert!(result.unwrap_err().contains("FXCT0002"));
                    }
                }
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
            }
        }
        for expression in [
            "generate-id(a)!=generate-id(a)",
            "generate-id(r/a)=generate-id(a)",
            "generate-id(a[1])=generate-id(a)",
            "generate-id(.)=generate-id(a)",
            "generate-id()=generate-id(a)",
            "generate-id($v)=generate-id(a)",
            "generate-id(p:a)=generate-id(a)",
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
fn selected_b28_parent_name_values() {
    let input = super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a id='x'>text<!--c--></a><p:b id='y'/><c xmlns='urn:default' id='z'/> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="name(..)"/>|<xsl:for-each select="r"><xsl:value-of select="name(..)"/>|<xsl:for-each select="*"><xsl:value-of select="name(..)"/>;</xsl:for-each><xsl:for-each select="a"><xsl:for-each select="text()"><xsl:value-of select="name(..)"/></xsl:for-each>:<xsl:for-each select="comment()"><xsl:value-of select="name(..)"/></xsl:for-each></xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each>|<xsl:for-each select="(r//@id)[1]"><xsl:value-of select="name(..)"/></xsl:for-each>:<xsl:for-each select="(r//@id)[2]"><xsl:value-of select="name(..)"/></xsl:for-each>:<xsl:for-each select="(r//@id)[3]"><xsl:value-of select="name(..)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let expected = "||r;r;r;a:a!r|a:p:b:c";
            super::source_arithmetic::measured_controls(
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
        }
        for expression in [
            "name(../..)",
            "name(parent::*)",
            "local-name(..)",
            "namespace-uri(..)",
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
fn selected_b29_qualified_child_values() {
    let input = super::source_numbers::input(
        "<r xmlns:q='urn:p' xmlns:p='urn:other'> <q:a>A<b>雪</b></q:a><a>plain</a><p:a>X</p:a><a xmlns='urn:p'>second</a> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (uri, expected) in [("urn:p", "!A雪"), ("urn:other", "!X"), ("urn:absent", "!")] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:unused" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">!<xsl:value-of xmlns:p="{uri}" select="p:a"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                super::source_arithmetic::measured_controls(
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
            }
        }
        let failure = program(version, "unbound:a").unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0081"));
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
        for expression in [
            "p:a/b",
            "r/p:a",
            "//p:a",
            "p:*",
            "*:a",
            "p:a[1]",
            "child::p:a",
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
fn selected_b29_named_ancestor_first_attribute() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//leaf">!<xsl:value-of select="ancestor::a[1]/@id"/>;<xsl:value-of select="ancestor::leaf[1]/@id"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (source, expected) in [
                (
                    "<a id='outer'><a id='inner'><leaf id='self'/></a></a>",
                    "!inner;",
                ),
                ("<a id='outer'><a><leaf/></a></a>", "!;"),
                (
                    "<a id='outer' xmlns:p='urn:p'><p:a id='wrong'><leaf/></p:a></a>",
                    "!outer;",
                ),
                (
                    "<a id='outer' xmlns:p='urn:p'><a p:id='wrong'><leaf/></a></a>",
                    "!;",
                ),
                ("<r><leaf/></r>", "!;"),
            ] {
                let input = super::source_numbers::input(source);
                super::source_arithmetic::measured_controls(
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
            }
        }
        for expression in [
            "ancestor::a[2]/@id",
            "ancestor::*[1]/@id",
            "ancestor::p:a[1]/@id",
            "ancestor::a[1]/@p:id",
            "(ancestor::a)[2]/@id",
            "(ancestor::a[2])/@id",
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
fn selected_b29_grouped_ancestor_attribute() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, nearest) in [
                ("(ancestor::a[1])/@id", true),
                ("(ancestor::a)[1]/@id", false),
                ("((ancestor::a))[1]/@id", false),
                ("(((ancestor::a)[1])/@id)", false),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//leaf">!<xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                for (source, near, first) in [
                    (
                        "<a id='outer'> <a id='inner'> <leaf/> </a> </a>",
                        "!inner",
                        "!outer",
                    ),
                    ("<a id='outer'><a><leaf/></a></a>", "!", "!outer"),
                    ("<a><a id='inner'><leaf/></a></a>", "!inner", "!"),
                    (
                        "<a id='outer' xmlns:p='urn:p'><p:a id='wrong'><leaf/></p:a></a>",
                        "!outer",
                        "!outer",
                    ),
                    (
                        "<a id='outer' xmlns:p='urn:p'><a p:id='wrong'><leaf/></a></a>",
                        "!",
                        "!outer",
                    ),
                    ("<r><leaf id='self'/></r>", "!", "!"),
                ] {
                    let expected = if nearest { near } else { first };
                    let input = super::source_numbers::input(source);
                    super::source_arithmetic::measured_controls(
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
                }
            }
        }
        for expression in [
            "(ancestor::a)[2]/@id",
            "(ancestor::*)[1]/@id",
            "(ancestor::p:a)[1]/@id",
            "(ancestor::a)[1]/@p:id",
            "(((ancestor::a)))[1]/@id",
            "(ancestor::a)[1]/@id[1]",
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
fn first_namespace_name_uses_effective_prefix_order() {
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="text"/>
        <xsl:template match="/">[<xsl:value-of select="name(namespace::*[1])"/>]<xsl:for-each select="r/*">[<xsl:value-of select="name(namespace::*[1])"/>|<xsl:value-of select="local-name(namespace::*[1])"/>]</xsl:for-each></xsl:template>
        </xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        for (source, expected) in [
            ("<r><c/><c xmlns:z='urn:z'/></r>", "[][xml|xml][xml|xml]"),
            (
                "<r xmlns:p='urn:p'><c/><c xmlns:z='urn:z' xmlns:a='urn:a'/><c xmlns='urn:d'/><c xmlns:p='urn:other'/></r>",
                "[][p|p][a|a][|][p|p]",
            ),
        ] {
            let doc = super::source_numbers::input(source);
            super::source_arithmetic::measured_controls(
                &compiled,
                &doc,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &doc,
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
                    &doc,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
}
