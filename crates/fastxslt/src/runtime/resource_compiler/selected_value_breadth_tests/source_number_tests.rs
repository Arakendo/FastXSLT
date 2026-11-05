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
