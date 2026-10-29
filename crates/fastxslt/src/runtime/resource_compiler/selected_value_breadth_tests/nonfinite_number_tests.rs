//! Bounded source-free nonfinite numeric admission through shared lowering.
use super::*;

#[test]
fn selected_b16_nonfinite_division() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("1 div 0", "Infinity"),
            ("-1 div 0", "-Infinity"),
            ("1 div -0", "-Infinity"),
            ("-1 div -0", "Infinity"),
            ("0 div 0", "NaN"),
            ("-0 div -0", "NaN"),
            ("boolean(1 div 0)", "true"),
            ("boolean(-1 div 0)", "true"),
            ("boolean(0 div 0)", "false"),
            ("boolean(-0 div -0)", "false"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "nonfinite",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "+1 div 0",
            "1.5 div 0",
            "2147483648 div 0",
            "r div 0",
            "boolean(boolean(1 div 0))",
            "1 div 0 = 1.5",
            "false() and 2 div 0",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    for expression in ["1 div 0", "boolean(0 div 0)"] {
        let compiled = program("2.0", expression).unwrap();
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
                "limit",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert!(
            execute(
                &compiled,
                &source(),
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .is_ok()
        );
    }
}

#[test]
fn selected_b16_nonfinite_constant_comparisons() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("1 div -0 = 2 div -0", "true"),
            ("1 div -0 = 1 div 0", "false"),
            ("0 div 0 >= 0", "false"),
            ("0 div 0 &lt; 0", "false"),
            ("0 div 0 = 0", "false"),
            ("0 div 0 != 0", "true"),
            ("0 div 0 &lt;= 0", "false"),
            ("0 div 0 > 0", "false"),
            ("0 = 0 div 0", "false"),
            ("0 != 0 div 0", "true"),
            ("1 div 0 > 2147483647", "true"),
            ("-1 div 0 &lt;= -2147483648", "true"),
            ("0 &lt; 1 div 0", "true"),
            ("-1 div -0 = 1 div 0", "true"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "nonfinite-comparison",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "1 div 0 = 1.5",
            "1.5 div 0 = 1",
            "r div 0 = 1",
            "1 div 0 = '1'",
            "boolean(1 div 0) = 1",
            "(1 div 0) = 1",
            "1 div 0 = 2147483648",
            "1 div 2 = 1",
            "1 div 0 = 1 div 0 = 1",
            "1 div 0 != 1 or true()",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    controls("0 div 0 != 0");
}

#[test]
fn b17_short_circuit_lexical_preflight() {
    let mut wrongly_accepted = Vec::new();
    for version in ["1.0", "3.0"] {
        for (expression, expected) in [
            ("false() and 1 div 0", Some("false")),
            ("true() or 1 div 0", Some("true")),
            ("false() and 1 d iv 0", None),
            ("true() o r 1 div 0", None),
            ("f alse() and 1 div 0", None),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            );
            let style = Document::from_parsed(
                parse_document(
                    "urn:b17:short-circuit",
                    xml.as_bytes(),
                    super::super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            if expected.is_none() {
                assert_eq!(
                    program(version, expression).unwrap_err().category,
                    FailureCategory::Unsupported
                );
            }
            let result = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style);
            match (result, expected) {
                (Ok(compiled), Some(expected)) => {
                    let input = source();
                    let mut measured = InvocationControl::unbounded();
                    assert_eq!(
                        execute(&compiled, &input, "valid", &mut measured).unwrap(),
                        expected
                    );
                    let used = measured.consumed(WorkDomain::ResultNode);
                    assert!(used > 0);
                    for limit in [used - 1, used] {
                        let mut limits = WorkLimits::unbounded();
                        limits.result_nodes = limit;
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
                        .cancelling_on_charge(WorkDomain::XsltInstruction, 0);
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
                (Ok(compiled), None) => {
                    let result = execute(
                        &compiled,
                        &source(),
                        "invalid",
                        &mut InvocationControl::unbounded(),
                    );
                    eprintln!(
                        "B17 C02 version={version} expression={expression:?} result={result:?}"
                    );
                    wrongly_accepted.push((version, expression));
                }
                (Err(error), Some(_)) => panic!("valid control rejected: {error:?}"),
                (Err(error), None) => {
                    assert_eq!(error.location.resource, "urn:b17:short-circuit");
                }
            }
        }
    }
    assert!(
        wrongly_accepted.is_empty(),
        "malformed expressions compiled: {wrongly_accepted:?}"
    );
}

#[test]
fn selected_b17_short_circuit_values() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("false() and 1 div 0", "false"),
            ("true() or 1 div 0", "true"),
            ("false ( )and 1 div 0", "false"),
            (" true() or 1&#x9;div&#xA;0 ", "true"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "short",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "true() and 1 div 0",
            "false() or 1 div 0",
            "false() and 2 div 0",
            "false() and @a",
            "false() and $missing",
            "false() and 1 d iv 0",
            "true() o r 1 div 0",
            "f alse() and 1 div 0",
            "false() and1 div 0",
            "fn:false() and 1 div 0",
            "(false() and 1 div 0)",
        ] {
            assert!(
                program(version, expression).is_err(),
                "{version}: {expression}"
            );
        }
    }
    controls("false() and 1 div 0");
    controls("true() or 1 div 0");
}

#[test]
fn selected_b18_nan_number_equality() {
    for version in ["1.0", "2.0", "3.0"] {
        for expression in [
            "number('xxx')=number('xxx')",
            "number('bad') = 0",
            "-2 = number('bad')",
            "number('invalid') = number('bad')",
        ] {
            let compiled = program(version, expression)
                .unwrap_or_else(|error| panic!("{version} {expression}: {error:?}"));
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "nan-equality",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "false"
            );
        }
        for expression in [
            "number('NaN') = number('bad')",
            "number('bad') != 0",
            "number('bad') &lt; 0",
            "number('bad') = +0",
            "number('bad') = number('2')",
            "number('bad') = r",
            "number('bad') = $v",
            "number('a=b') = 0",
            "number('bad') = 0 = 0",
            "number('bad') = 1.5",
        ] {
            let error = program(version, expression).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
    controls("number('bad') = 0");
}

#[test]
fn selected_b18_nan_arithmetic() {
    for version in ["1.0", "2.0", "3.0"] {
        for expression in [
            "(2 + number('xxx'))",
            "2 * -number('bad')",
            "2 - number('bad')",
            "2 div number('bad')",
            "2 mod number('bad')",
            "number('bad') + -2",
            "-number('bad') * number('invalid')",
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "nan-arithmetic",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "NaN",
                "{version} {expression}"
            );
        }
        for expression in [
            "number('bad') + r",
            "number('bad') + 1.5",
            "number('bad') + number('2')",
            "number('bad') + $v",
            "number('bad') + (2 + 3)",
            "floor(number('bad')) + 1",
            "fn:number('bad') + 2",
            "number('bad') + +2",
            "number('NaN') + 2",
        ] {
            let error = program(version, expression).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
    controls("2 * -number('bad')");
}

#[test]
fn selected_b18_nan_integral() {
    for version in ["1.0", "2.0", "3.0"] {
        for expression in [
            "floor(number('bad'))",
            "ceiling(number('xxx'))",
            "round(number('invalid'))",
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "nan-integral",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "NaN"
            );
        }
        for expression in [
            "floor(number('NaN'))",
            "floor(number('2'))",
            "floor(number(r))",
            "floor(number('bad') + 1)",
            "floor(round(number('bad')))",
            "fn:floor(number('bad'))",
        ] {
            let error = program(version, expression).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{expression}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
    controls("round(number('bad'))");
}
