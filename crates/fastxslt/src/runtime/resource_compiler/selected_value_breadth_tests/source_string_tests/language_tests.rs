//! Selected language values and language-filtered child selections.
use super::*;

#[test]
fn selected_b15_language_value() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b15-lang",
            b"<r xml:lang='EN-us'><a/><b xml:lang='fr'/><c xml:lang=''/><d lang='fr'/></r>",
            super::super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("lang('en')", "truefalsefalsetrue"),
            ("lang('en-US')", "truefalsefalsetrue"),
            ("lang('e')", "falsefalsefalsefalse"),
            ("lang('fr')", "falsetruefalsefalse"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "lang",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        assert_eq!(
            execute(
                &program(version, "lang('en')").unwrap(),
                &input,
                "document",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "false"
        );
    }
    excluded(&[
        "fn:lang('en')",
        "lang(@a)",
        "lang('en',.)",
        "lang('en') or true()",
        "lang()",
    ]);
    source_controls_in("lang('en')", "false", &[WorkDomain::XPathNodeVisit]);
}

#[test]
fn selected_b22_attribute_language_child_value() {
    let input = Document::from_parsed(parse_document("urn:b22-lang", b"<r xml:lang='EN-us'><p id='x'>inherited</p><p id='x'>later</p><p id='f' xml:lang='fr'>French</p><p id='e' xml:lang=''>empty</p><p id='n' xmlns='urn:no'>wrong</p><p xmlns:q='urn:q' q:id='n'>wrong</p><p id='plain' lang='fr'>still-English</p></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("p[@id='x' and lang('en')]", "inherited"),
            ("p[@id='x' and lang('EN-US')]", "inherited"),
            ("p[@id='x' and lang('e')]", ""),
            ("p[@id='f' and lang('en')]", ""),
            ("p[@id='f' and lang('FR')]", "French"),
            ("p[@id='e' and lang('en')]", ""),
            ("p[@id='n' and lang('en')]", ""),
            ("p[@id='plain' and lang('en')]", "still-English"),
            ("p[@id='missing' and lang('en')]", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let expected = format!("{expected}|r");
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &input, "lang", &mut measured).unwrap(),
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
            for excluded in [
                "p[lang('en')]",
                "p[@id='x' or lang('en')]",
                "p[lang('en') and @id='x']",
                "p[@id='x' and lang($l)]",
                "p[@id='x' and lang('en')]/a",
                "q:p[@id='x' and lang('en')]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(expression, excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b22_two_child_language_value() {
    let input = Document::from_parsed(parse_document("urn:b22-lang-path", b"<r xml:lang='en'><g xml:lang='fr'><p>French</p><p xml:lang='EN-us'>first-English</p></g><g><p>second-English</p></g><g xmlns='urn:no'><p>wrong</p></g><g><p xmlns='urn:no'>wrong</p></g><g><p xml:lang=''>empty-language</p></g></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("g/p[lang('en')]", "first-English"),
            ("g/p[lang('FR')]", "French"),
            ("g/p[lang('en-US')]", "first-English"),
            ("g/p[lang('de')]", ""),
            ("g/missing[lang('en')]", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let expected = format!("{expected}|r");
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &input, "lang", &mut measured).unwrap(),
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
            for excluded in [
                "p[lang('en')]",
                "a/g/p[lang('en')]",
                "g//p[lang('en')]",
                "g/p[lang('en')][1]",
                "g/q:p[lang('en')]",
                "g/p[lang($l)]",
                "g/p[lang('en') or true()]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(expression, excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b24_ancestor_language_attribute_value() {
    let expression = "ancestor-or-self::*[@xml:lang]/@xml:lang";
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/a"><xsl:value-of select="{expression}"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            for (input, expected) in [
                ("<r xml:lang='en'> <a xml:lang='en-US'/></r>", "en|a"),
                ("<r><a xml:lang='fr'/></r>", "fr|a"),
                ("<r xml:lang=''><a xml:lang='en'/></r>", "|a"),
                ("<r><a/></r>", "|a"),
                (
                    "<r xmlns:p='urn:wrong' p:lang='wrong'><a xml:lang='fr'/></r>",
                    "fr|a",
                ),
            ] {
                let source = Document::from_parsed(
                    parse_document(
                        "urn:b24-language-attribute",
                        input.as_bytes(),
                        super::super::super::super::super::XML_LIMITS,
                    )
                    .unwrap(),
                )
                .unwrap();
                let mut measured = InvocationControl::unbounded();
                assert_eq!(
                    execute(&compiled, &source, "read", &mut measured).unwrap(),
                    expected
                );
                for domain in [WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode] {
                    let used = measured.consumed(domain);
                    if used == 0 {
                        assert_eq!(domain, WorkDomain::XdmStringValueNode);
                        continue;
                    }
                    for limit in [used - 1, used] {
                        let mut limits = WorkLimits::unbounded();
                        match domain {
                            WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                            WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = limit,
                            _ => unreachable!(),
                        }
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
                }
                let mut cancelled = InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0);
                assert!(
                    execute(&compiled, &source, "cancel", &mut cancelled)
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
    excluded(&[
        "ancestor-or-self::*[@xml:lang][1]/@xml:lang",
        "ancestor::*[@xml:lang]/@xml:lang",
        "ancestor-or-self::*[@id]/@id",
        "ancestor-or-self::*[@xml:lang]/@id",
    ]);
}
