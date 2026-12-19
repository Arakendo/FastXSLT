//! Shared source-number compatibility repair; selected admission remains separate.
use super::*;

#[test]
fn b16_c01_source_number_cardinality_preflight() {
    let mut legacy_many = None;
    for version in ["3.0", "1.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="number(r/n)"/></xsl:template></xsl:stylesheet>"#
        );
        let stylesheet = Document::from_parsed(
            parse_document(
                "urn:b16-c01:style",
                xml.as_bytes(),
                super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        let compiled = compile_stylesheet(&stylesheet).unwrap();
        for (label, xml) in [
            ("single", "<r><n>7</n></r>"),
            ("empty", "<r/>"),
            ("many", "<r><n>7</n><n>9</n></r>"),
        ] {
            let input = Document::from_parsed(
                parse_document(
                    "urn:b16-c01:source",
                    xml.as_bytes(),
                    super::super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            let result = execute(
                &compiled,
                &input,
                "source-number-preflight",
                &mut InvocationControl::unbounded(),
            );
            eprintln!("B16-C01\t{version}\t{label}\t{result:?}");
            match label {
                "single" => assert_eq!(result.unwrap(), "7"),
                "empty" => assert_eq!(result.unwrap(), "NaN"),
                "many" if version == "3.0" => assert!(result.unwrap_err().contains("XPTY0004")),
                "many" => legacy_many = Some(result),
                _ => unreachable!(),
            }
        }
    }
    assert_eq!(
        legacy_many.unwrap(),
        Ok("7".to_owned()),
        "XPath 1.0 number(node-set) converts the first node in document order"
    );
}

pub(super) fn ordinary(version: &str, expression: &str, strip: bool) -> StylesheetProgram {
    let strip = if strip {
        r#"<xsl:strip-space elements="*"/>"#
    } else {
        ""
    };
    let xml = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
    );
    let stylesheet = Document::from_parsed(
        parse_document(
            "urn:b16-c01:style",
            xml.as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    compile_stylesheet(&stylesheet).unwrap()
}
pub(super) fn input(xml: &str) -> Document {
    Document::from_parsed(
        parse_document(
            "urn:b16-c01:source",
            xml.as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn b16_c01_legacy_number_lexical_and_consumers() {
    for (value, expected) in [
        ("  001.25&#x9;", "1.25"),
        (".5", "0.5"),
        ("5.", "5"),
        ("-0", "0"),
        ("9007199254740993", "9007199254740992"),
        ("bad", "NaN"),
        ("", "NaN"),
        ("+7", "NaN"),
        ("1e2", "NaN"),
        ("&#xA0;7&#xA0;", "NaN"),
    ] {
        let source = input(&format!("<r><n>{value}</n><n>9</n></r>"));
        for expression in ["number(r/n)", "string(number(r/n))"] {
            assert_eq!(
                execute(
                    &ordinary("1.0", expression, false),
                    &source,
                    "lexical",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{expression}: {value}"
            );
        }
    }
    let source = input("<r><n>7</n><n>9</n></r>");
    for (expression, expected) in [
        ("number(r/n)=(7 div 1)", "true"),
        ("number(r/n)!=(7 div 1)", "false"),
        ("number(r/missing)", "NaN"),
    ] {
        assert_eq!(
            execute(
                &ordinary("1.0", expression, false),
                &source,
                "consumer",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    {
        let expression = "number(r/n)";
        let failure = execute(
            &ordinary("3.0", expression, false),
            &source,
            "modern",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(failure.contains("XPTY0004") && failure.contains("urn:b16-c01:style"));
    }
    for version in ["1.0", "2.0", "3.0"] {
        assert_eq!(
            program(version, "number(r/*)").unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn b16_c01_number_controls_views_and_reuse() {
    let source = input("<r>  <n>7</n><n>9</n></r>");
    let compiled = ordinary("1.0", "number(r/n)", true);
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(&compiled, &source, "measure", &mut measured).unwrap(),
        "7"
    );
    for domain in [
        WorkDomain::XPathNodeVisit,
        WorkDomain::XdmStringValueNode,
        WorkDomain::XPathOperation,
    ] {
        assert!(
            execute(
                &compiled,
                &source,
                "cancel",
                &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        let required = measured.consumed(domain);
        assert!(required > 0);
        for budget in [required - 1, required] {
            let mut limits = WorkLimits::unbounded();
            match domain {
                WorkDomain::XPathNodeVisit => limits.xpath_node_visits = budget,
                WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = budget,
                WorkDomain::XPathOperation => limits.xpath_operations = budget,
                _ => unreachable!(),
            }
            let result = execute(
                &compiled,
                &source,
                "budget",
                &mut InvocationControl::new(CancellationToken::new(), limits),
            );
            if budget == required {
                assert_eq!(result.unwrap(), "7");
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
    }
    assert_eq!(
        execute(
            &compiled,
            &source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "7"
    );
    let text_source = input("<r>  <a/>7</r>");
    assert_eq!(
        execute(
            &ordinary("1.0", "number(r/text())", false),
            &text_source,
            "preserve",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "NaN"
    );
    assert_eq!(
        execute(
            &ordinary("1.0", "number(r/text())", true),
            &text_source,
            "strip",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "7"
    );
}

#[test]
fn selected_b16_named_source_number() {
    for version in ["1.0", "2.0", "3.0"] {
        for (xml, expected) in [
            ("<r><n>7</n><n>9</n></r>", "7"),
            ("<r><n>bad</n><n>9</n></r>", "NaN"),
            ("<r/>", "NaN"),
            ("<r><n>9007199254740993</n></r>", "9007199254740992"),
            ("<r><n> -0 </n></r>", "0"),
        ] {
            let compiled = program(version, "number(r/n)").unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input(xml),
                    "selected-number",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "number(/r/n)",
            "number(r/@n)",
            "number(r/n[1])",
            "number(p:n)",
            "fn:number(r/n)",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    let compiled = program("2.0", "number(r/n)").unwrap();
    let source = input("<r><n>7</n><n>9</n></r>");
    for domain in [
        WorkDomain::XPathNodeVisit,
        WorkDomain::XdmStringValueNode,
        WorkDomain::XPathOperation,
    ] {
        assert!(
            execute(
                &compiled,
                &source,
                "cancel",
                &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
    }
    let mut limits = WorkLimits::unbounded();
    limits.xpath_operations = 0;
    assert!(
        execute(
            &compiled,
            &source,
            "budget",
            &mut InvocationControl::new(CancellationToken::new(), limits)
        )
        .unwrap_err()
        .contains("FXCT0002")
    );
    assert_eq!(
        execute(
            &compiled,
            &source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "7"
    );
}

#[test]
fn b16_c02_literal_integral_binary64_preflight() {
    let source = input("<r/>");
    let mut mismatches = Vec::new();
    for (expression, expected) in [
        ("round(0.49999999999999999)", "1"),
        ("floor(0.99999999999999999)", "1"),
        ("ceiling(1.00000000000000001)", "1"),
        ("round(-1.5)", "-1"),
    ] {
        let compiled = ordinary("1.0", expression, false);
        let actual = execute(
            &compiled,
            &source,
            "integral-preflight",
            &mut InvocationControl::unbounded(),
        );
        eprintln!("B16-C02\t{expression}\texpected={expected}\tactual={actual:?}");
        if actual.as_deref() != Ok(expected) {
            mismatches.push((expression, expected, actual));
        }
    }
    assert!(
        mismatches.is_empty(),
        "XPath 1.0 integral arguments convert to binary64 first: {mismatches:?}"
    );
}

#[test]
fn b16_c02_literal_integral_policy_and_boundaries() {
    use crate::xpath::constant_numeric_experiment::fold_xslt10_literal_integral as fold;
    let source = input("<r/>");
    for (expression, expected) in [
        ("round(0.49999999999999994)", "0"),
        ("round(-0.5)", "0"),
        ("round(-0.0)", "0"),
        ("round(-2.5)", "-2"),
        ("round(4503599627370497)", "4503599627370497"),
        ("floor(9007199254740993)", "9007199254740992"),
        ("ceiling(-1.00000000000000001)", "-1"),
        ("floor(.5)", "0"),
        ("ceiling(1.)", "1"),
    ] {
        assert_eq!(fold(expression).as_deref(), Some(expected));
        let compiled = ordinary("1.0", expression, false);
        assert_eq!(
            execute(
                &compiled,
                &source,
                "legacy",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    for (expression, expected) in [
        ("round(0.49999999999999999)", "0"),
        ("floor(0.99999999999999999)", "0"),
        ("ceiling(1.00000000000000001)", "2"),
    ] {
        let compiled = ordinary("3.0", expression, false);
        assert_eq!(
            execute(
                &compiled,
                &source,
                "modern",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    for expression in [
        "round(r/n)",
        "floor('bad')",
        "round(1 div 2)",
        "floor(1e2)",
        "ceiling(+1)",
        "round()",
        "round(NaN)",
    ] {
        assert_eq!(fold(expression), None, "{expression}");
    }
    assert_eq!(fold(&format!("floor({})", "9".repeat(400))), None);
    assert_eq!(
        fold(&format!("ceiling(0.{}1)", "0".repeat(400))).as_deref(),
        Some("0")
    );
}

#[test]
fn selected_b16_literal_integral_functions() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("floor(1.9)", "1"),
            ("ceiling(-1.9)", "-1"),
            ("round(-1.5)", "-1"),
            ("round(-0.5)", "0"),
            ("round(0.49999999999999999)", "1"),
            ("floor(0.99999999999999999)", "1"),
            ("ceiling(1.00000000000000001)", "1"),
            ("floor(.5)", "0"),
            ("ceiling(1.)", "1"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "integral",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "floor(r/*)",
            "ceiling(.)",
            "round('1.5')",
            "round(1 div 2)",
            "round(floor(1.5))",
            "floor(1.9)!=1",
            "fn:floor(1.9)",
            "round()",
            "floor(1e2)",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    let compiled = program("2.0", "round(0.49999999999999999)").unwrap();
    assert!(
        execute(
            &compiled,
            &source(),
            "cancel",
            &mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::XsltInstruction, 0)
        )
        .unwrap_err()
        .contains("FXCT0001")
    );
    let mut limits = WorkLimits::unbounded();
    limits.result_nodes = 0;
    assert!(
        execute(
            &compiled,
            &source(),
            "budget",
            &mut InvocationControl::new(CancellationToken::new(), limits)
        )
        .unwrap_err()
        .contains("FXCT0002")
    );
    assert_eq!(
        execute(
            &compiled,
            &source(),
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "1"
    );
}

#[test]
fn selected_b16_context_number() {
    for version in ["1.0", "2.0", "3.0"] {
        for expression in ["number()", "number(.)", "number( . )", "number( )"] {
            for (xml, expected) in [
                ("<r> 7 </r>", "7"),
                ("<r/>", "NaN"),
                ("<r>bad</r>", "NaN"),
                ("<r>1<n>2</n>3</r>", "123"),
                ("<r>9007199254740993</r>", "9007199254740992"),
            ] {
                let compiled = program(version, expression).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input(xml),
                        "context-number",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for expression in [
            "number(@a)",
            "number(/r)",
            "string(number(/r))",
            "number(.,1)",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    let compiled = program("2.0", "number()").unwrap();
    for domain in [WorkDomain::XPathOperation, WorkDomain::XdmStringValueNode] {
        assert!(
            execute(
                &compiled,
                &input("<r>7</r>"),
                "cancel",
                &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
    }
    let mut limits = WorkLimits::unbounded();
    limits.xpath_operations = 0;
    assert!(
        execute(
            &compiled,
            &input("<r>7</r>"),
            "limit",
            &mut InvocationControl::new(CancellationToken::new(), limits)
        )
        .unwrap_err()
        .contains("FXCT0002")
    );
    assert_eq!(
        execute(
            &compiled,
            &input("<r>8</r>"),
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "8"
    );
}

#[test]
fn b16_c03_source_integral_compatibility_preflight() {
    let mut mismatches = Vec::new();
    for function in ["floor", "ceiling", "round"] {
        let expression = format!("{function}(r/n)");
        let legacy = ordinary("1.0", &expression, false);
        let modern = ordinary("3.0", &expression, false);
        assert!(
            execute(
                &modern,
                &input("<r><n>7</n><n>9</n></r>"),
                "modern",
                &mut InvocationControl::unbounded()
            )
            .unwrap_err()
            .contains("XPTY0004")
        );
        assert_eq!(
            execute(
                &modern,
                &input("<r/>"),
                "modern",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            ""
        );
        for (label, xml, expected) in [
            ("single", "<r><n>7</n></r>", "7"),
            ("empty", "<r/>", "NaN"),
            ("many", "<r><n>7</n><n>9</n></r>", "7"),
            ("invalid", "<r><n>bad</n></r>", "NaN"),
            (
                "precision",
                "<r><n>9007199254740993</n></r>",
                "9007199254740992",
            ),
        ] {
            let actual = execute(
                &legacy,
                &input(xml),
                "legacy",
                &mut InvocationControl::unbounded(),
            );
            eprintln!("B16-C03\t{function}\t{label}\texpected={expected}\tactual={actual:?}");
            if actual.as_deref() != Ok(expected) {
                mismatches.push((function, label, expected, actual));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "legacy integral functions convert node-set through number(): {mismatches:?}"
    );
}

#[test]
fn b16_c03_source_integral_controls_and_lexical() {
    use crate::xpath::constant_numeric_experiment::{IntegralFunction, evaluate_xslt10_integral};
    assert!(evaluate_xslt10_integral(IntegralFunction::Round, -0.0).is_sign_negative());
    assert!(evaluate_xslt10_integral(IntegralFunction::Round, -0.5).is_sign_negative());
    for function in ["floor", "ceiling", "round"] {
        let compiled = ordinary("1.0", &format!("{function}(r/n)"), false);
        for (value, expected) in [
            (" 7&#x9;", "7"),
            ("+7", "NaN"),
            ("1e2", "NaN"),
            ("&#xA0;7", "NaN"),
            ("-0", "0"),
        ] {
            assert_eq!(
                execute(
                    &compiled,
                    &input(&format!("<r><n>{value}</n><n>9</n></r>")),
                    "lexical",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        assert_eq!(
            execute(
                &compiled,
                &input(&format!("<r><n>{}</n></r>", "9".repeat(400))),
                "range",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "Infinity"
        );
    }
}

#[test]
fn b16_c03_source_integral_controls_and_views() {
    for function in ["floor", "ceiling", "round"] {
        let compiled = ordinary("1.0", &format!("{function}(r/n)"), false);
        let source = input("<r><n>7</n><n>9</n></r>");
        let mut measured = InvocationControl::unbounded();
        assert_eq!(
            execute(&compiled, &source, "measure", &mut measured).unwrap(),
            "7"
        );
        for domain in [
            WorkDomain::XPathNodeVisit,
            WorkDomain::XdmStringValueNode,
            WorkDomain::XPathOperation,
        ] {
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            let required = measured.consumed(domain);
            assert!(required > 0);
            for budget in [required - 1, required] {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::XPathNodeVisit => limits.xpath_node_visits = budget,
                    WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = budget,
                    WorkDomain::XPathOperation => limits.xpath_operations = budget,
                    _ => unreachable!(),
                }
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
                    &mut InvocationControl::new(CancellationToken::new(), limits),
                );
                if budget == required {
                    assert_eq!(result.unwrap(), "7");
                } else {
                    assert!(result.unwrap_err().contains("FXCT0002"));
                }
            }
        }
        let mut limits = WorkLimits::unbounded();
        limits.result_nodes = 0;
        assert!(
            execute(
                &compiled,
                &source,
                "result-limit",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert_eq!(
            execute(
                &compiled,
                &source,
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "7"
        );
        for (strip, expected) in [(false, "NaN"), (true, "7")] {
            assert_eq!(
                execute(
                    &ordinary("1.0", &format!("{function}(r/text())"), strip),
                    &input("<r>  <n/>7</r>"),
                    "view",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        assert_eq!(
            program("1.0", &format!("{function}(r/*)"))
                .unwrap_err()
                .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_b16_named_source_integral() {
    for version in ["1.0", "2.0", "3.0"] {
        for (function, expected) in [("floor", "1"), ("ceiling", "2"), ("round", "2")] {
            let compiled = program(version, &format!("{function}(r/n)")).unwrap();
            for (xml, expected) in [
                ("<r><n>1.5</n><n>9</n></r>", expected),
                ("<r/>", "NaN"),
                ("<r><n>bad</n></r>", "NaN"),
                ("<r><n>9007199254740993</n></r>", "9007199254740992"),
            ] {
                assert_eq!(
                    execute(
                        &compiled,
                        &input(xml),
                        "selected-integral",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for expression in [
            "floor(.)",
            "round(/r)",
            "ceiling(r/@n)",
            "floor(r/n[1])",
            "floor(r/*)",
            "round(p:n)",
            "floor(number(r/n))",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    let compiled = program("2.0", "floor(r/n)").unwrap();
    for domain in [
        WorkDomain::XPathNodeVisit,
        WorkDomain::XdmStringValueNode,
        WorkDomain::XPathOperation,
    ] {
        assert!(
            execute(
                &compiled,
                &input("<r><n>7</n><n>9</n></r>"),
                "cancel",
                &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
    }
    let mut limits = WorkLimits::unbounded();
    limits.xpath_operations = 0;
    assert!(
        execute(
            &compiled,
            &input("<r/>"),
            "empty-limit",
            &mut InvocationControl::new(CancellationToken::new(), limits)
        )
        .unwrap_err()
        .contains("FXCT0002")
    );
    assert_eq!(
        execute(
            &compiled,
            &input("<r><n>7</n></r>"),
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "7"
    );
}

#[test]
fn selected_b24_context_number_string() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for focus in [".", "r"] {
                for expression in ["string(number(.))", "string(number())"] {
                    let xml = format!(
                        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                    );
                    let xml = if focus == "." {
                        xml.replace(r#"<xsl:for-each select=".">"#, "")
                            .replace("</xsl:for-each>", "")
                    } else {
                        xml
                    };
                    let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                    for (lexical, expected) in [
                        ("  001.25&#x9;", "1.25"),
                        ("0.0000000000001", "0.0000000000001"),
                        ("-0", "0"),
                        ("9007199254740993", "9007199254740992"),
                        ("bad", "NaN"),
                        ("", "NaN"),
                        ("+7", "NaN"),
                        ("1e2", "NaN"),
                        ("&#xA0;7", "NaN"),
                    ] {
                        assert_eq!(
                            execute(
                                &compiled,
                                &input(&format!("<r>{lexical}</r>")),
                                "context-number",
                                &mut InvocationControl::unbounded()
                            )
                            .unwrap(),
                            expected
                        );
                    }
                    context_number_string_controls(&compiled, "7");
                }
            }
        }
        for expression in [
            "string(number(r))",
            "string(-1 + number(.))",
            "string(number(@v))",
            "string(number($v))",
            "string(number(.,.))",
            "string(string(number(.)))",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

fn context_number_string_controls(compiled: &StylesheetProgram, expected: &str) {
    let source = input("<r>7</r>");
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(compiled, &source, "measure", &mut measured).unwrap(),
        expected
    );
    for domain in [WorkDomain::XdmStringValueNode, WorkDomain::XPathOperation] {
        let used = measured.consumed(domain);
        assert!(used > 0);
        for limit in [used - 1, used] {
            let mut limits = WorkLimits::unbounded();
            match domain {
                WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = limit,
                WorkDomain::XPathOperation => limits.xpath_operations = limit,
                _ => unreachable!(),
            }
            let result = execute(
                compiled,
                &source,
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
                compiled,
                &source,
                "cancel",
                &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
    }
    assert_eq!(
        execute(
            compiled,
            &source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn selected_b24_context_number_product_string() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for focus in [".", "r"] {
                for expression in ["string(-1 * number(.))", "string(number(.) * -1)"] {
                    let body = format!(r#"<xsl:value-of select="{expression}"/>"#);
                    let body = if focus == "." {
                        body
                    } else {
                        format!(r#"<xsl:for-each select="r">{body}</xsl:for-each>"#)
                    };
                    let xml = format!(
                        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
                    );
                    let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                    for (value, expected) in [
                        ("1.25", "-1.25"),
                        ("-2", "2"),
                        ("0", "0"),
                        ("-0", "0"),
                        ("bad", "NaN"),
                        ("", "NaN"),
                        ("+7", "NaN"),
                        ("1e2", "NaN"),
                        ("&#xA0;7", "NaN"),
                        ("9007199254740993", "-9007199254740992"),
                        ("0.0000000000001", "-0.0000000000001"),
                    ] {
                        assert_eq!(
                            execute(
                                &compiled,
                                &input(&format!("<r>{value}</r>")),
                                "context-product",
                                &mut InvocationControl::unbounded()
                            )
                            .unwrap(),
                            expected
                        );
                    }
                    context_number_string_controls(&compiled, "-7");
                }
            }
        }
        for (expression, expected) in [
            ("string(2 * number(.))", "14"),
            ("string(number(.) * .5)", "3.5"),
            ("string(0 * number(.))", "0"),
        ] {
            context_number_string_controls(&program(version, expression).unwrap(), expected);
        }
        for expression in [
            "string(-1 + number(.))",
            "string(-1 div number(.))",
            "string(-1 * number(r))",
            "string(number(.) * number(.))",
            "string(-1 * number(.) * 2)",
            "string($v * number(.))",
            "string(-1 * fn:number(.))",
            "string(-1 * number())",
            "string(number() * -1)",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b24_child_number_arithmetic_equality() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for expression in ["(number(k) = (4 div 10000))", "(number(k) = (0.0001 * 4))"] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                for (xml, expected) in [
                    ("<r><k>0.0004</k><k>9</k></r>", "true"),
                    ("<r><k>9</k><k>0.0004</k></r>", "false"),
                    ("<r>  <k> 0.0004&#x9;</k> </r>", "true"),
                    ("<r/>", "false"),
                    ("<r><k>bad</k></r>", "false"),
                    ("<r><k>4e-4</k></r>", "false"),
                    ("<r><k>+0.0004</k></r>", "false"),
                    ("<r><k>&#xA0;0.0004</k></r>", "false"),
                ] {
                    assert_eq!(
                        execute(
                            &compiled,
                            &input(xml),
                            "child-number-comparison",
                            &mut InvocationControl::unbounded()
                        )
                        .unwrap(),
                        expected
                    );
                }
                child_number_equality_controls(&compiled);
            }
        }
        let compiled = program(version, "(number(r) = (9007199254740992 * 1))").unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input("<r>9007199254740993</r>"),
                "rounding",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "true"
        );
        for expression in [
            "(number(r/k) = (7 div 4))",
            "(number(@v) = (7 div 4))",
            "(number(p:k) = (7 div 4))",
            "(number(k[1]) = (7 div 4))",
            "(number(k) != (7 div 4))",
            "(number(k) = (4 + 3))",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

fn child_number_equality_controls(compiled: &StylesheetProgram) {
    let source = input("<r><k>0.0004</k><k>9</k></r>");
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(compiled, &source, "measure", &mut measured).unwrap(),
        "true"
    );
    for domain in [
        WorkDomain::XPathNodeVisit,
        WorkDomain::XdmStringValueNode,
        WorkDomain::XPathOperation,
    ] {
        let used = measured.consumed(domain);
        assert!(used > 0);
        for limit in [used - 1, used] {
            let mut limits = WorkLimits::unbounded();
            match domain {
                WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = limit,
                WorkDomain::XPathOperation => limits.xpath_operations = limit,
                _ => unreachable!(),
            }
            let result = execute(
                compiled,
                &source,
                "budget",
                &mut InvocationControl::new(CancellationToken::new(), limits),
            );
            if limit == used {
                assert_eq!(result.unwrap(), "true");
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        assert!(
            execute(
                compiled,
                &source,
                "cancel",
                &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
    }
    assert_eq!(
        execute(
            compiled,
            &source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "true"
    );
}

#[test]
fn selected_any_implicit_count_uses_expanded_names_across_subtrees() {
    let source = input(
        "<r xmlns:p='urn:n' xmlns:q='urn:n'><g><a x='1'/><p:a/></g><g><a x='2'/><q:a/></g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="r/g/*"/></xsl:template>
        <xsl:template match="*"><xsl:number level="any" format="(01)"/><xsl:apply-templates select="@*"/>;</xsl:template>
        <xsl:template match="@*"><xsl:number level="any"/></xsl:template>
        </xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        let expected = "(01)1;(01);(02)1;(02);";
        super::source_arithmetic::measured_controls(
            &program,
            &source,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 12);
        assert!(
            execute(&program, &source, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &program,
                &source,
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn selected_multiple_decimal_separators_follow_lineage_depth() {
    let source = input("<r><x/><a><x/><a/><a><x/><a><a><x/></a></a></a></a></r>");
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="x"><xsl:number level="multiple" count="a" format="1+1-1"/>;</xsl:template>
        </xsl:stylesheet>"#;
    for (format, expected) in [
        ("1+1-1", ";1;1+2;1+2-1-1;"),
        ("1-1+1-1+1", ";1;1-2;1-2+1-1;"),
    ] {
        let program = selected(&[(PRINCIPAL, &sheet.replace("1+1-1", format))]).unwrap();
        super::source_arithmetic::measured_controls(
            &program,
            &source,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 10);
        assert!(
            execute(&program, &source, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
    }
    for format in [
        "1-1-1-1-1-1",
        "1++1",
        "-1+1",
        "1+1-",
        "1+A",
        "01-1",
        "1.1",
        "{$f}",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet.replace("1+1-1", format))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{format}"
        );
    }
}

#[test]
fn selected_multiple_numbering_orders_ancestors_before_matching_siblings() {
    let source = input("<r xmlns:p='urn:p'><a/><a><a/><p:a/><b/><a/></a></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/a/*">
          <xsl:number level="multiple"/>:<xsl:number level="multiple" count="a|b" from="missing" format="1"/>:<xsl:number level="multiple" count="a|b" from="a"/><xsl:text>;</xsl:text>
        </xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 20);
        assert!(
            execute(&program, &source, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
        super::source_arithmetic::measured_controls(
            &program,
            &source,
            "2.1:2.1:;1:2:;1:2.2:2;2.2:2.3:;",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
}

#[test]
fn selected_single_level_numbering_matches_omitted_level() {
    let source = input(
        "<r xmlns:p='urn:n' xmlns:q='urn:n'><a/><p:a/><!--gap--><other/><q:a/><a/><a xmlns='urn:else'/><q:a/></r>",
    );
    let plain = "1|1;1;1;2;2;1;3;";
    let padded = "(01)|(01);(01);(01);(02);(02);(01);(03);";
    for version in ["1.0", "2.0", "3.0"] {
        let stylesheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:number/>|<xsl:apply-templates select="r/*"/></xsl:template><xsl:template match="*"><xsl:number/>;</xsl:template></xsl:stylesheet>"#
        );
        let mut visits = Vec::new();
        for (instruction, expected) in [
            ("<xsl:number/>", plain),
            ("<xsl:number level='single'/>", plain),
            ("<xsl:number level='single' format='1'/>", plain),
            ("<xsl:number format='(01)'/>", padded),
            ("<xsl:number level='single' format='(01)'/>", padded),
        ] {
            let sheet = stylesheet.replace("<xsl:number/>", instruction);
            let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            super::source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "number-visits", &mut measured).unwrap(),
                expected
            );
            visits.push(measured.consumed(WorkDomain::XPathNodeVisit));
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 3);
            assert!(
                execute(&compiled, &source, "number-cancel", &mut cancelled)
                    .unwrap_err()
                    .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &source,
                    "number-reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        assert!(
            visits
                .iter()
                .all(|visits_for_case| *visits_for_case == visits[0])
        );
        for attributes in [
            "level='multiple' value='1'",
            "level='multiple' format='{$fmt}'",
            "level='any' value='1'",
            "level='any' format='{$fmt}'",
            "level='{$v}'",
            "level='single' count='a|*'",
            "level='single' from='r/s'",
            "level='single' format='i'",
            "level='single' format='{$fmt}'",
            "level='single' format='1.1'",
            "level='single' format='1' lang='en'",
            "level='single' value='1'",
        ] {
            let sheet = stylesheet.replace("<xsl:number/>", &format!("<xsl:number {attributes}/>"));
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{attributes}"
            );
        }
    }
}

#[test]
fn selected_single_level_numbering_bounds_its_static_decimal_format() {
    let prefix = ".".repeat(63);
    for (format, accepted) in [(format!("{prefix}1"), true), (format!("{prefix}01"), false)] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:number level="single" format="{format}"/></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]);
        if accepted {
            assert_eq!(
                execute(
                    &compiled.unwrap(),
                    &input("<r/>"),
                    "single-format-limit",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                format
            );
        } else {
            let err = compiled.unwrap_err();
            assert_eq!(err.category, FailureCategory::Unsupported);
            assert_eq!(err.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_position_number_uses_sorted_and_nested_focus() {
    let source = input("<r><n id='B'><k/></n><n id='A'><k/><k/></n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:number value="position()"/>|<xsl:for-each select="r/n"><xsl:sort select="@id"/><xsl:value-of select="@id"/>:<xsl:number value="position()" format="01"/>[<xsl:for-each select="k"><xsl:number value="position()" format="(001) "/></xsl:for-each>]<xsl:number value="position()"/>;</xsl:for-each>|<xsl:number value="position()"/></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let expected = "1|A:01[(001) (002) ]1;B:02[(001) ]2;|1";
        let explicit = sheet.replace("<xsl:number ", "<xsl:number level='single' ");
        let single = selected(&[(PRINCIPAL, &explicit)]);
        if version == "1.0" {
            super::source_arithmetic::measured_controls(
                &single.unwrap(),
                &source,
                expected,
                &[WorkDomain::XPathOperation, WorkDomain::ResultNode],
            );
        } else {
            assert_eq!(single.unwrap_err().category, FailureCategory::Unsupported);
        }
        super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            expected,
            &[WorkDomain::XPathOperation, WorkDomain::ResultNode],
        );
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathOperation, 2);
        assert!(
            execute(&compiled, &source, "number-cancel", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &compiled,
                &source,
                "number-reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn selected_position_number_static_format_boundary_and_exclusions() {
    let seed = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:number value="position()"/></xsl:template></xsl:stylesheet>"#;
    let prefix = ".".repeat(63);
    let sheet = seed.replace(
        r#"value="position()""#,
        &format!(r#"value="position()" format="{prefix}1""#),
    );
    let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
    assert_eq!(
        execute(
            &compiled,
            &input("<r/>"),
            "format-edge",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        format!("{prefix}1")
    );

    let overlong = format!("value='position()' format='{prefix}(1'");
    for attributes in [
        "value='last()'",
        "value='position() + 1'",
        "value='position()' level='multiple'",
        "value='position()' level='any'",
        "value='position()' level='single' count='n'",
        "value='position()' level='single' from='r'",
        "value='position()' level='single' format='{$fmt}'",
        "value='position()' from='r'",
        "value='position()' count='k'",
        "value='position()' grouping-size='3' grouping-separator=','",
        "value='position()' lang='en'",
        "value='position()' format=''",
        "value='position()' format='(0)'",
        "value='position()' format='1.1'",
        "value='position()' format='i'",
        "value='position()' format='１'",
        "value='position()' format='«1»'",
        "value='position()' format='{$fmt}'",
        "value='position()' format='{{1}}'",
        overlong.as_str(),
    ] {
        let guarded = seed.replace(r#"value="position()""#, attributes);
        let err = selected(&[(PRINCIPAL, &guarded)]).unwrap_err();
        assert_eq!(err.category, FailureCategory::Unsupported, "{attributes}");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_context_number_recovers_before_format_and_restores_focus() {
    let source = input("<r><n>abc</n><n/><n>0.42</n><n>1<x>.5</x></n><n> 033 </n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/n"><xsl:number value="." format="(001)"/>|</xsl:for-each><xsl:value-of select="position()"/></xsl:template>
        </xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        let expected = "NaN|NaN|0.42|(002)|(033)|1";
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmStringValueNode, 2);
        assert!(
            execute(&compiled, &source, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
        super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            expected,
            &[
                WorkDomain::XPathOperation,
                WorkDomain::XdmStringValueNode,
                WorkDomain::ResultNode,
            ],
        );
        for attrs in [
            r#"value="./n""#,
            r#"value="." level="any""#,
            r#"value="." count="n""#,
            r#"value="." from="r""#,
            r#"value="." format="I""#,
            r#"value="." grouping-size="3""#,
        ] {
            let guarded = xml.replace(r#"value="." format="(001)""#, attrs);
            let error = selected(&[(PRINCIPAL, &guarded)]).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{attrs}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_positive_literal_number_formats_and_message() {
    let source = input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:message><xsl:number value="0002" format="[01]"/></xsl:message><xsl:number value="1"/>|<xsl:number value="000000000000007" format="(001) "/>|<xsl:number value="10000000000"/>|<xsl:number value="999999999999999" format="[01]"/></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let mut control = InvocationControl::unbounded();
        assert_eq!(
            execute(&compiled, &source, "literal-format", &mut control).unwrap(),
            "1|(007) |10000000000|[999999999999999]"
        );
        assert_eq!(control.messages(), ["[02]"]);
    }
}

#[test]
fn selected_positive_literal_number_result_limits_and_reuse() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:number value="10000000000" format="[01]"/></xsl:template></xsl:stylesheet>"#;
    let compiled = selected(&[(PRINCIPAL, sheet)]).unwrap();
    let source = input("<r/>");
    let expected = "[10000000000]";
    for limit in [0, 12, 13] {
        let mut limits = WorkLimits::unbounded();
        limits.result_text_bytes = limit;
        let mut control = InvocationControl::new(CancellationToken::new(), limits);
        let result = execute(&compiled, &source, "literal-limit", &mut control);
        if limit == 13 {
            assert_eq!(result.unwrap(), expected);
            assert_eq!(control.consumed(WorkDomain::ResultTextByte), limit);
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
    }
    let mut cancelled =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 0);
    assert!(
        execute(&compiled, &source, "literal-cancel", &mut cancelled)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            &compiled,
            &source,
            "literal-reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn selected_positive_literal_number_refuses_adjacent_shapes() {
    for attributes in [
        "value='0'",
        "value='000000000000000'",
        "value='0000000000000001'",
        "value='1000000000000000'",
        "value='+1'",
        "value='-1' format='1'",
        "value='&apos;1&apos;' format='1'",
        "value='1.0' format='(1)'",
        "value='1e1'",
        "value='１'",
        "value='1 + 1'",
        "value='1' level='single'",
        "value='1' grouping-size='3' grouping-separator=','",
        "value='1' format='i'",
        "value='1' format='1.1'",
        "value='1' format='{$fmt}'",
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:number {attributes}/></xsl:template></xsl:stylesheet>"#
        );
        let error = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{attributes}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_single_from_number_with_present_absent_and_self_boundaries() {
    let source = input(
        "<r><section><a/><b/><a/></section><other><a/><a/></other><section><a/></section></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:number level="single" from="section"/>:<xsl:for-each select="a"><xsl:number level="single" from="section" format="(01)"/></xsl:for-each>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let expected = "1:(01)(02);1:(01)(02);2:(01);";
        super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 4);
        assert!(
            execute(&compiled, &source, "from-cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &compiled,
                &source,
                "from-reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn single_from_union_recognizes_each_boundary_and_stops_at_the_nearest() {
    let source = input(
        "<r xmlns:p='urn:p'><doc><a><x/></a><b><x/></b></doc><chapter><a><x/></a></chapter><p:doc><a><x/></a></p:doc></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:for-each select="*"><xsl:number level="single" from="doc|chapter"/>:<xsl:for-each select="x"><xsl:number level="single" from="doc|chapter|doc|d|e" count="a|b" format="01"/>:<xsl:number level="single" from="doc|chapter" count="r"/></xsl:for-each>;</xsl:for-each></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let expected = "1:01:;1:02:;1:01:;1::;";
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 12);
        assert!(
            execute(&compiled, &source, "union-cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
        super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
}

#[test]
fn selected_any_from_resets_at_preceding_or_self_boundaries() {
    let source = input("<r xmlns:p='urn:p'><a/><a/><b/><a/><p:b/><a/><d/><a/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/*"><xsl:number level="any" from="b|d" format="(1)"/>;</xsl:for-each></xsl:template>
        </xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        super::source_arithmetic::measured_controls(
            &program,
            &source,
            // Empty E23 lists preserve the format punctuation at each reset.
            "(1);(2);();(1);(1);(2);();(1);",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 20);
        assert!(
            execute(&program, &source, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
    }
}

#[test]
fn selected_number_attribute_counts_use_only_matching_elements() {
    let source = input(
        "<r xmlns:p='urn:p'><a/><a p:k='y'/><a k='y'/><a k='n'/><p:a k='y'/><a k='y'/><a k=''/></r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/*">
        <xsl:number level="single" count="a[@k='y']" from="r"/>:<xsl:number level="any" count="a[@k='y']" from="g|r"/>:<xsl:number level="single" count="a[@k='']"/><xsl:text>;</xsl:text>
        </xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let program = selected(&[(PRINCIPAL, sheet)]).unwrap();
    let mut cancel =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 25);
    assert!(
        execute(&program, &source, "cancel", &mut cancel)
            .unwrap_err()
            .contains("FXCT0001")
    );
    super::source_arithmetic::measured_controls(
        &program,
        &source,
        "::;::;1:1:;:1:;:1:;2:2:;:2:1;",
        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
    );
    for pattern in [
        "a[@k='y']|b",
        "a[@k='x/y']",
        "a[@k='x|y']",
        "*[@k='y']",
        "a[@k='y'][1]",
        "a[@k=$v]",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet.replace("a[@k='y']", pattern))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{pattern}"
        );
    }
    for guard in ["level='multiple' count", "count", "level='single' from"] {
        let changed = sheet.replace(
            r#"level="single" count="a[@k='']""#,
            &format!(r#"{guard}="a[@k='']""#),
        );
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_single_from_number_bounds() {
    let sheet_for = |attrs: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:number {attrs}/></xsl:template></xsl:stylesheet>"#
        )
    };
    let longest = "a".repeat(4096);
    let within = sheet_for(&format!("level='single' from='{longest}'"));
    assert!(selected(&[(PRINCIPAL, &within)]).is_ok());
    let overlong = format!("level='single' from='{longest}a'");
    let branch = "a".repeat(4094);
    let union = sheet_for(&format!(
        "level='single' from='{branch}|b' count='{branch}|c'"
    ));
    assert!(selected(&[(PRINCIPAL, &union)]).is_ok());
    for attrs in [
        "from='section'",
        "level='single' from=''",
        "from='a|b'",
        "level='single' from='a|b|c|d|e|f'",
        "level='single' from='a| b'",
        "level='single' from='a||b'",
        "level='single' from='a|*'",
        "level='single' from='a|p:b' xmlns:p='urn:p'",
        "level='single' from='a|b[1]'",
        "level='single' from='a|b' value='1'",
        format!("level='single' from='{branch}a|b'").as_str(),
        "level='single' from='*'",
        "level='single' from='a/b'",
        "level='single' from='a[1]'",
        "xmlns:q='urn:q' level='single' from='q:a'",
        "level='single' from='é'",
        "level='single' from='a' xpath-default-namespace='urn:t'",
        "level='single' from='a' count='a|b|c|d|e|f'",
        "level='single' from='a' count='a' value='1'",
        "level='single' from='a|b' count='a[1]'",
        "level='single' from='a' count='b' format='i'",
        "level='single' from='a' count='b' lang='en'",
        "level='single' from='a' count='b' xpath-default-namespace='urn:t'",
        "level='single' from='a' value='1'",
        "level='single' from='a' format='i'",
        "level='any' from='a|b|c|d|e|f'",
        "level='any' from='a/*'",
        "level='any' from='a' value='1'",
        "level='multiple' from='a/b'",
        overlong.as_str(),
    ] {
        let sheet = sheet_for(attrs);
        let err = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
        assert_eq!(err.category, FailureCategory::Unsupported, "{attrs}");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_single_named_count_uses_nearest_matching_ancestor_and_sibling_position() {
    let source = input("<r><a><b/></a><x><b/></x><a><b/></a></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:number count="a"/>:<xsl:for-each select="b"><xsl:number level="single" count="a" format="01"/></xsl:for-each>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let expected = "1:01;:;2:02;";
        super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 4);
        assert!(
            execute(&compiled, &source, "count-cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &compiled,
                &source,
                "count-reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn single_count_and_from_distinguish_self_ancestor_and_overlap() {
    let source = input("<r><a><x/></a><b><x/></b><c><x/></c><a><x/></a></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:number level="single" from="missing" count="a|b"/>:<xsl:for-each select="x"><xsl:number level="single" from="missing" count="a|b"/>:<xsl:number level="single" from="r" count="a|b" format="01"/>:<xsl:number level="single" from="a" count="a"/>:<xsl:number level="single" from="b" count="r"/></xsl:for-each>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            "1::01:1:;2::02::;::::;3::03:2:;",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
}

#[test]
fn single_count_union_numbers_matching_siblings_once() {
    let source = input(
        "<r xmlns:p='urn:p'><a><x/></a><p:a><x/></p:a><?b skip?><b><x/></b><c><x/></c><a><x/></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:number count="a|b"/>:<xsl:for-each select="x"><xsl:number level="single" count="b|a|a|d|e" format="01"/></xsl:for-each>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            "1:01;:;2:02;:;3:03;",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
}

#[test]
fn selected_any_named_count_resets_before_count_and_credits_each_node_once() {
    let source = input("<r xmlns:p='urn:p'><x/><a/><b/><p:a/><a/><d/><a/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/*">
          <xsl:number level="any" count="a|b|a"/>:<xsl:number level="any" count="a|b" from="b|d" format="01"/><xsl:text>;</xsl:text>
        </xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 20);
        assert!(
            execute(&program, &source, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
        super::source_arithmetic::measured_controls(
            &program,
            &source,
            ":;1:01;2:;2:;3:01;3:;4:01;",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
}

#[test]
fn selected_single_named_count_keeps_adjacent_numbering_patterns_guarded() {
    let sheet_for = |attrs: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:number {attrs}/></xsl:template></xsl:stylesheet>"#
        )
    };
    let longest = "a".repeat(4096);
    assert!(selected(&[(PRINCIPAL, &sheet_for(&format!("count='{longest}'")))]).is_ok());
    let branch = "a".repeat(4094);
    assert!(selected(&[(PRINCIPAL, &sheet_for(&format!("count='{branch}|b'")))]).is_ok());
    for attrs in [
        format!("count='{longest}a'").as_str(),
        format!("count='{branch}a|b'").as_str(),
        "count=''",
        "count='a|b|c|d|e|f'",
        "count='a||b'",
        "count='a|'",
        "count='|b'",
        "count='a |b'",
        "count='a|&#xe9;'",
        "count='a|p:b' xmlns:p='urn:p'",
        "count='a|b[1]'",
        "count='a|b' from='r'",
        "count='a|b' value='1'",
        "count='a|b|c|d|e|f' level='any'",
        "count='a|b' level='any' from='r/s'",
        "count='a|b' level='any' value='1'",
        "count='a|b' format='i'",
        "count='*'",
        "count='a/b'",
        "count='a[1]'",
        "xmlns:q='urn:q' count='q:a'",
        "count='&#xE9;'",
        "count='a' xpath-default-namespace='urn:t'",
        "count='a' from='a'",
        "count='a' value='1'",
        "count='a' format='i'",
        "count='a[1]' level='any'",
        "count='a[1]' level='multiple'",
        "count='a' lang='en'",
    ] {
        let error = selected(&[(PRINCIPAL, &sheet_for(attrs))]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{attrs}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn number_list_affixes_survive_empty_selection_and_dynamic_formats() {
    let source = input("<r><item/></r>");
    for version in ["1.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
            <xsl:output method="text"/>
            <xsl:variable name="fmt" select="'(1.1) '"/>
            <xsl:template match="/"><xsl:for-each select="r/item">
                <xsl:number level="single" count="absent" format="{{$fmt}}"/>|<xsl:number level="multiple" count="absent" format="{{$fmt}}"/>|<xsl:number level="any" count="absent" format="{{$fmt}}"/>|<xsl:number count="item" format="(1)"/>
            </xsl:for-each></xsl:template>
        </xsl:stylesheet>"#
        );
        let compiled = compile_stylesheet(&input(&sheet)).unwrap();
        super::source_arithmetic::measured_controls(
            &compiled,
            &source,
            "() |() |() |(1)",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
}

#[test]
fn named_single_alphabetic_count_keeps_suffix_and_rollover() {
    let source = input(&format!(
        "<r xmlns:p='urn:p'><p:n/>{}</r>",
        "<n/>".repeat(27)
    ));
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:number count="n" format="A."/></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let upper = ".A.B.C.D.E.F.G.H.I.J.K.L.M.N.O.P.Q.R.S.T.U.V.W.X.Y.Z.AA.";
    for (token, expected) in [("A.", upper.to_owned()), ("a.", upper.to_ascii_lowercase())] {
        let xml = style.replace("A.", token);
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        super::source_arithmetic::measured_controls(
            &program,
            &source,
            &expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
    for attrs in [
        r#"count="n|m""#,
        r#"count="n" from="r""#,
        r#"count="n" level="single""#,
    ] {
        let xml = style.replace(r#"count="n""#, attrs);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{attrs}"
        );
    }
}

#[test]
fn named_any_roman_count_keeps_prior_matches_and_decimal_fallback() {
    let source = input("<r><other/><n/><other/><n/><n/><n/><n/><n/><n/><n/><n/></r>");
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:number count="n" level="any" format="i."/></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let lower = ".i.i.ii.iii.iv.v.vi.vii.viii.ix.";
    for (token, expected) in [("i.", lower.to_owned()), ("I.", lower.to_ascii_uppercase())] {
        let xml = style.replace("i.", token);
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        super::source_arithmetic::measured_controls(
            &program,
            &source,
            &expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
    let end = selected(&[(PRINCIPAL, &style.replace("r/*", "r/end"))]).unwrap();
    for (count, expected) in [(3999, "mmmcmxcix."), (4000, "4000.")] {
        let xml = format!("<r>{}<end/></r>", "<n/>".repeat(count));
        let mut limits = super::super::super::super::XML_LIMITS;
        limits.max_events = 2 * count + 8;
        let many = Document::from_parsed(
            parse_document("urn:roman-range", xml.as_bytes(), limits).unwrap(),
        )
        .unwrap();
        assert_eq!(
            execute(&end, &many, "range", &mut InvocationControl::unbounded()).unwrap(),
            expected
        );
    }
    for attrs in [r#"count="n|m""#, r#"count="n" from="r""#, r#"count="*""#] {
        let xml = style.replace(r#"count="n""#, attrs);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{attrs}"
        );
    }
}

#[test]
fn selected_unformatted_decimal_numbers_round_at_half() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:number value="1.0"/></xsl:template></xsl:stylesheet>"#;
    let source = input("<r/>");
    for (value, expected) in [
        ("1.0", "1"),
        ("-1", "-1"),
        ("-0002", "-2"),
        ("-2147483648", "-2147483648"),
        ("-999999999999999", "-999999999999999"),
        (".0", "0"),
        (".499999", "0.499999"),
        (".5", "1"),
        (
            ".00000000000000000000000000001",
            "0.00000000000000000000000000001",
        ),
        (".50000000000000000000000000000000", "1"),
        ("1999.499999999", "1999"),
        ("1999.5", "2000"),
        ("999.999999999999", "1000"),
        ("99999999999999.5", "100000000000000"),
    ] {
        let style = sheet.replace("value=\"1.0", &format!("value=\"{value}"));
        for profile in [false, true] {
            super::source_arithmetic::measured_controls(
                &compiler_program(&style, profile),
                &source,
                expected,
                &[
                    WorkDomain::XPathOperation,
                    WorkDomain::ResultNode,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    for value in [
        "1.0000000000000",
        "100000000000000.1",
        "-1.2",
        "-0",
        "- 1",
        "-1000000000000000",
        "'-1'",
        "0.5",
        ".500000000000000000000000000000000",
        ".5e1",
        ".５",
        "-.5",
        ".5.5",
        "2.",
        "1.0e3",
        "'1.5x'",
        "1.５",
    ] {
        let style = sheet.replace("value=\"1.0", &format!("value=\"{value}"));
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{value}"
        );
    }
    for version in ["2.0", "3.0"] {
        for value in [".5", "1.0", "-1"] {
            let style = sheet
                .replacen("1.0", version, 1)
                .replace("value=\"1.0", &format!("value=\"{value}"));
            assert_eq!(
                selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_quoted_number_literals_use_shared_numeric_conversion() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:number value="'1999'"/></xsl:template></xsl:stylesheet>"#;
    let source = input("<r/>");
    for (value, expected) in [
        ("'1999'", "1999"),
        ("'1999.5'", "2000"),
        ("&quot;0001&quot;", "1"),
        ("'1.5'", "2"),
        ("'999.499999999999'", "999"),
    ] {
        let style = sheet.replace("'1999'", value);
        for profile in [false, true] {
            super::source_arithmetic::measured_controls(
                &compiler_program(&style, profile),
                &source,
                expected,
                &[WorkDomain::XPathOperation, WorkDomain::ResultNode],
            );
        }
    }
    for value in [
        "' 1'",
        "'+1'",
        "'0'",
        "'.1'",
        "'1e3'",
        "'1' + '2'",
        "'1234567890123456'",
        "'1.0000000000000'",
    ] {
        let style = sheet.replace("'1999'", value);
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{value}"
        );
    }
    for version in ["2.0", "3.0"] {
        let style = sheet.replacen("1.0", version, 1);
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
