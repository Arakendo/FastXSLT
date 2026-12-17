//! Existing context-default string operations under selected policy.
use super::*;

#[test]
fn selected_b13_text_node_normalization() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b13-text",
            "<r> first 雪😀 <b>child</b> later <!--split--> last <?p hidden?><empty/></r>"
                .as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("normalize-space(r/text())", "first 雪😀"),
            ("normalize-space(r/b/text())", "child"),
            ("normalize-space(r/empty/text())", ""),
            ("normalize-space(text())", ""),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "text",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        let compiled = program(version, "normalize-space(r/text())").unwrap();
        for domain in [WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode] {
            assert!(
                execute(
                    &compiled,
                    &input,
                    "text-cancel",
                    &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            let mut limits = WorkLimits::unbounded();
            if domain == WorkDomain::XPathNodeVisit {
                limits.xpath_node_visits = 0;
            } else {
                limits.xdm_string_value_nodes = 0;
            }
            assert!(
                execute(
                    &compiled,
                    &input,
                    "text-budget",
                    &mut InvocationControl::new(CancellationToken::new(), limits)
                )
                .unwrap_err()
                .contains("FXCT0002")
            );
        }
        assert_eq!(
            execute(
                &compiled,
                &input,
                "text-reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "first 雪😀"
        );
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="normalize-space(text())"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        assert_eq!(
            execute(
                &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                &input,
                "text-focus",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "first 雪😀"
        );
        for expression in [
            "normalize-space(text()/r)",
            "normalize-space(/r/text())",
            "normalize-space(r/*/text())",
            "normalize-space(r/text()[1])",
            "normalize-space(r/comment())",
            "normalize-space(r/node())",
            "normalize-space(r/@a)",
            "string-length(text())",
            "normalize-space(string(text()))",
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
fn selected_b13_context_strings() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b13-context",
            "<r> A <a>雪😀</a><!--hidden--><?p hidden?> B </r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("string-length()", "8"),
            ("string-length ()", "8"),
            ("string-length(.)", "8"),
            ("normalize-space()", "A 雪😀 B"),
            ("normalize-space(.)", "A 雪😀 B"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "context",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            assert!(
                execute(
                    &compiled,
                    &input,
                    "context-cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            let mut limits = WorkLimits::unbounded();
            limits.xdm_string_value_nodes = 0;
            assert!(
                execute(
                    &compiled,
                    &input,
                    "context-budget",
                    &mut InvocationControl::new(CancellationToken::new(), limits)
                )
                .unwrap_err()
                .contains("FXCT0002")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "context-reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            controls(expression);
        }
    }
}

#[test]
fn selected_b13_context_iteration_and_whitespace() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [("string-length()", "33"), ("normalize-space()", "onetwo")] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/group/a"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "iteration",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        let nbsp = Document::from_parsed(
            parse_document(
                "urn:b13-nbsp",
                "<r> \u{a0} A \u{a0} </r>".as_bytes(),
                super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        assert_eq!(
            execute(
                &program(version, "normalize-space()").unwrap(),
                &nbsp,
                "nbsp",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "\u{a0} A \u{a0}"
        );
        for expression in [
            "normalize-space(@a)",
            "normalize-space(r/@a)",
            "string-length(@a)",
            "string-length(.,.)",
            "normalize-space(.,.)",
            "fn:normalize-space()",
            "fn:string-length()",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn translated_context_prefix_matches_complete_translation() {
    for (search, replacement, prefix) in [
        ("0123456789", "9999999999", "9"),
        ("aba", "XYQ", "XY"),
        ("az", "a", "aa"),
        ("az", "", ""),
        ("ab", "", "x"),
        ("😀x", "雪😀", "雪😀"),
        ("", "", "ab"),
    ] {
        let style = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="r">!<xsl:if test="starts-with(translate(., '{search}', '{replacement}'), '{prefix}')">Y</xsl:if></xsl:template></xsl:stylesheet>"#
        );
        for selected_profile in [false, true] {
            let program = compiler_program(&style, selected_profile);
            for value in ["", "5", "a", "ab", "ababx", "zzaaz", "😀x", "abc"] {
                let input = source_numbers::input(&format!("<r><n>{value}</n></r>"));
                let full = crate::xpath::static_string_experiment::evaluate_translate(
                    value,
                    search,
                    replacement,
                );
                let expected = if full.starts_with(prefix) { "!Y" } else { "!" };
                source_arithmetic::measured_controls(
                    &program,
                    &input,
                    expected,
                    &[
                        WorkDomain::XPathOperation,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ],
                );
            }
        }
    }
}

#[test]
fn translated_prefix_keeps_literal_and_condition_boundaries() {
    let sheet = |expr: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:if test="{expr}">ok</xsl:if></xsl:template></xsl:stylesheet>"#
        )
    };
    let limited = |n| {
        sheet(&format!(
            "starts-with(translate(.,'a','b'),'{}')",
            "é".repeat(n)
        ))
    };
    selected(&[(PRINCIPAL, &limited(64))]).unwrap();
    let expr = "starts-with(translate(.,'a','b'),'b')";
    for other in [
        limited(65),
        sheet(expr).replace("1.0", "2.0"),
        sheet(&expr.replace(".,", "r,")),
        sheet(&expr.replace("'a'", "$map")),
        sheet(&expr.replace("'b'", "'b' + 'c'")),
        sheet(&format!("not({expr})")),
        sheet(expr)
            .replace("<xsl:if", "<xsl:choose><xsl:when")
            .replace("</xsl:if>", "</xsl:when></xsl:choose>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}
