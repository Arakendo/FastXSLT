//! B19 shared arithmetic preflight; selected admission remains guarded.
use super::*;

#[test]
fn b19_source_arithmetic_preflight() {
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="a+b"/></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let style = Document::from_parsed(
        parse_document(
            "urn:b19:style",
            xml.as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let compiled =
        crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap();
    let mut mismatches = Vec::new();
    for (source, expected) in [
        ("<r><a>2</a><b>3</b></r>", "5"),
        ("<r><a>2</a><a>99</a><b>3</b></r>", "5"),
        ("<r><a> &#x9;2&#xA; </a><b>3</b></r>", "5"),
        ("<r><a>&#xA0;2&#xA0;</a><b>3</b></r>", "NaN"),
        ("<r><a>+2</a><b>3</b></r>", "NaN"),
        ("<r><a>word</a><b>3</b></r>", "NaN"),
        ("<r><b>3</b></r>", "NaN"),
    ] {
        let input = Document::from_parsed(
            parse_document(
                "urn:b19:source",
                source.as_bytes(),
                super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        let actual = execute(
            &compiled,
            &input,
            "arithmetic-preflight",
            &mut InvocationControl::unbounded(),
        );
        arithmetic_controls(&compiled, &input, expected);
        if actual.as_deref() != Ok(expected) {
            mismatches.push(format!("{source}: expected {expected}, actual {actual:?}"));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

fn arithmetic_controls(compiled: &StylesheetProgram, source: &Document, expected: &str) {
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(compiled, source, "measure", &mut measured).unwrap(),
        expected
    );
    for domain in [WorkDomain::XPathNodeVisit, WorkDomain::XPathOperation] {
        let used = measured.consumed(domain);
        assert!(used > 0);
        for limit in [used - 1, used] {
            let mut limits = WorkLimits::unbounded();
            match domain {
                WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                WorkDomain::XPathOperation => limits.xpath_operations = limit,
                _ => unreachable!(),
            }
            let result = execute(
                compiled,
                source,
                "limit",
                &mut InvocationControl::new(CancellationToken::new(), limits),
            );
            if limit == used {
                assert_eq!(result.unwrap(), expected);
            } else {
                let error = result.unwrap_err();
                assert!(error.contains("FXCT0002"));
                assert!(error.contains("limit"));
            }
        }
    }
    let token = CancellationToken::new();
    token.cancel();
    assert!(
        execute(
            compiled,
            source,
            "cancel",
            &mut InvocationControl::new(token, WorkLimits::unbounded())
        )
        .unwrap_err()
        .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            compiled,
            source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn selected_b19_child_arithmetic() {
    let source = Document::from_parsed(parse_document("urn:b19:source", b"<r><a>2</a><a>99</a><b>3</b><bad>word</bad><nbsp>&#xA0;2&#xA0;</nbsp><n-1>4</n-1></r>", super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a+b", "5"),
            ("a * b", "6"),
            ("n-1+b", "7"),
            ("bad+a", "NaN"),
            ("a*bad", "NaN"),
            ("missing+b", "NaN"),
            ("nbsp*b", "NaN"),
        ] {
            let compiled = selected_child_program(version, expression).unwrap();
            arithmetic_controls(&compiled, &source, expected);
        }
        for excluded in [
            "a div b",
            "a mod b",
            "a+b+c",
            "(a+b)",
            "a/@v+b",
            "a+2",
            "p:a+b",
            "a+number(b)",
            "$a+b",
        ] {
            assert_eq!(
                selected_child_program(version, excluded)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

fn selected_child_program(
    version: &str,
    expression: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    selected(&[(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        ),
    )])
}

#[test]
fn selected_b19_child_subtraction() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b19:source",
            b"<r><n-2>2</n-2><n-2>99</n-2><n-1>3</n-1><bad>word</bad><a-b>literal-name</a-b></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("n-2 - n-1", "-1"),
            ("n-1 - n-2", "1"),
            ("n-2 - n-2", "0"),
            ("bad - n-1", "NaN"),
            ("n-2 - missing", "NaN"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, expression).unwrap(),
                &source,
                expected,
            );
        }
        assert_eq!(
            execute(
                &selected_child_program(version, "a-b").unwrap(),
                &source,
                "name",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "literal-name"
        );
        for expression in [
            "n-2 - n-1 - bad",
            "(n-2 - n-1)",
            "n-2/@a - n-1/@a",
            "n-2 - 3",
        ] {
            assert_eq!(
                selected_child_program(version, expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b19_attribute_arithmetic() {
    let source = Document::from_parsed(parse_document("urn:b19:source", b"<r><a/><a k='2'/><a k='99'/><b k='3'/><bad k='word'/><nbsp k='&#xA0;2&#xA0;'/><xml k=' &#x9;2&#xA; '/></r>", super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a/@k+b/@k", "5"),
            ("(a/@k)*(b/@k)", "6"),
            ("(a/@k)+b/@k", "5"),
            ("bad/@k+a/@k", "NaN"),
            ("a/@k*bad/@k", "NaN"),
            ("missing/@k+b/@k", "NaN"),
            ("nbsp/@k*b/@k", "NaN"),
            ("xml/@k+b/@k", "5"),
            ("a/@missing+b/@k", "NaN"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, expression).unwrap(),
                &source,
                expected,
            );
        }
        for expression in [
            "a/@k+b",
            "a/@k - b/@k",
            "a/@k div b/@k",
            "a/@k mod b/@k",
            "((a/@k))+b/@k",
            "a/*/@k+b/@k",
            "a/@p:k+b/@k",
            "a/@k+b/@k+a/@k",
            "-a/@k+b/@k",
        ] {
            assert_eq!(
                selected_child_program(version, expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn b19_nested_conversion_preflight() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b19:source",
            b"<r/>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let mut mismatches = Vec::new();
    for (expression, expected) in [
        ("number(string(1.0))=1", "true"),
        ("number(string(2.0))=1", "false"),
        ("number(string(-0))=0", "true"),
        ("1.00000000000000001=1", "true"),
        ("number(string(1.00000000000000001))=1", "true"),
        ("number(string(9007199254740993))=9007199254740992", "true"),
        ("1=number(string(1.00000000000000001))", "true"),
        ("number(string(1.0000000000000002))=1", "false"),
        ("string(number(9007199254740993))=9007199254740993", "true"),
        (
            "string(number(1.00000000000000001))=string(number(1))",
            "true",
        ),
        ("'1.00000000000000001'='1'", "false"),
    ] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
        );
        let style = Document::from_parsed(
            parse_document(
                "urn:b19:conversion",
                xml.as_bytes(),
                super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        let compiled =
            crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap();
        let actual = execute(
            &compiled,
            &input,
            "conversion",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        if actual != expected {
            mismatches.push(format!(
                "{expression}: expected {expected}, actual {actual}"
            ));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
}

#[test]
fn selected_b19_nested_numeric_equality() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("number(string(1.0))=1", "true"),
            ("number(string(2))=1", "false"),
            ("number(string(-0))=0", "true"),
            ("number(string(1.00000000000000001))=1", "true"),
            ("1=number(string(1.00000000000000001))", "true"),
            ("number(string(1.0000000000000002))=1", "false"),
            ("number(string(9007199254740993))=9007199254740992", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "selected-conversion",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            controls(expression);
        }
        for expression in [
            "number(string(path))=1",
            "number(string($v))=1",
            "number(string(1+2))=3",
            "number(string(1e2))=100",
            "number(string(1))!=1",
            "number(string(1))=number(string(1))",
            "number(string(1))=1=1",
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
fn selected_b19_negative_child_arithmetic() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b19:source",
            b"<r><n-2>2</n-2><n-2>99</n-2><n-1>3</n-1><bad>word</bad></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("n-2+-n-1", "-1"),
            ("n-2 - -n-1", "5"),
            ("-n-2 --n-1", "1"),
            ("-n-2*-n-1", "6"),
            ("-n-2+n-1", "1"),
            ("-bad+n-1", "NaN"),
            ("n-2*-missing", "NaN"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, expression).unwrap(),
                &source,
                expected,
            );
        }
        for expression in [
            "--n-2+n-1",
            "(-n-2)+n-1",
            "-n-2+3",
            "-n-2/n-1+n-1",
            "-n-2 div n-1",
            "-n-2 mod n-1",
            "-n-2+n-1+bad",
        ] {
            assert_eq!(
                selected_child_program(version, expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b19_negative_attribute_subtraction() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b19:source",
            b"<r><n-2/><n-2 k='2'/><n-2 k='99'/><n-1 k='3'/><neg k='-3'/><bad k='word'/></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("-n-2/@k --n-1/@k", "1"),
            ("-(n-2/@k) - -(n-1/@k)", "1"),
            ("-n-1/@k - -n-2/@k", "-1"),
            ("-n-2/@k - -neg/@k", "-5"),
            ("-bad/@k - -n-1/@k", "NaN"),
            ("-n-2/@k - -missing/@k", "NaN"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, expression).unwrap(),
                &source,
                expected,
            );
        }
        for expression in [
            "-n-2/@k+n-1/@k",
            "-n-2/@k*-n-1/@k",
            "-n-2/@k - n-1/@k",
            "-((n-2/@k)) - -n-1/@k",
            "(-n-2/@k - -n-1/@k)",
            "-n-2/@k - -3",
            "-n-2/@k - -p:n-1/@k",
        ] {
            assert_eq!(
                selected_child_program(version, expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b19_child_multiplication_chain() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b19:source",
            b"<r><a>2</a><a>99</a><b>3</b><half>.5</half><bad>word</bad></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a*b*half".to_owned(), "3"),
            (["a"; 10].join("*"), "1024"),
            (["a"; 16].join("*"), "65536"),
            ("a*bad*b".to_owned(), "NaN"),
            ("a*b*missing".to_owned(), "NaN"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, &expression).unwrap(),
                &source,
                expected,
            );
        }
        for expression in [
            ["a"; 17].join("*"),
            "a*b+half".to_owned(),
            "(a*b)*half".to_owned(),
            "a*-b*half".to_owned(),
            "a*b*2".to_owned(),
            "a/@k*b/@k*half/@k".to_owned(),
            "a*b*$v".to_owned(),
        ] {
            assert_eq!(
                selected_child_program(version, &expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}
