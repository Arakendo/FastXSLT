//! Legacy constant-arithmetic domain repair and bounded admission evidence.
use super::source_numbers::{input, ordinary};
use super::*;

#[test]
fn b16_c04_finite_arithmetic_precision_preflight() {
    let mut mismatches = Vec::new();
    for (expression, legacy_expected, modern_expected) in [
        (
            "9007199254740993 + 1",
            "9007199254740992",
            "9007199254740994",
        ),
        (
            "9007199254740993 * 1",
            "9007199254740992",
            "9007199254740993",
        ),
        (
            "9007199254740993 div 1",
            "9007199254740992",
            "9007199254740993",
        ),
        ("9007199254740993 mod 2", "0", "1"),
    ] {
        let legacy = ordinary("1.0", expression, false);
        let modern = ordinary("3.0", expression, false);
        let actual = execute(
            &legacy,
            &input("<r/>"),
            "legacy-arithmetic",
            &mut InvocationControl::unbounded(),
        );
        assert_eq!(
            execute(
                &modern,
                &input("<r/>"),
                "modern-arithmetic",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            modern_expected
        );
        eprintln!("B16-C04\t{expression}\texpected={legacy_expected}\tactual={actual:?}");
        if actual.as_deref() != Ok(legacy_expected) {
            mismatches.push((expression, legacy_expected, actual));
        }
    }
    assert!(
        mismatches.is_empty(),
        "legacy finite arithmetic converts operands and computes using binary64: {mismatches:?}"
    );
}

#[test]
fn b16_c04_arithmetic_domains_and_controls() {
    use crate::xpath::constant_numeric_experiment::fold_xslt10_finite_arithmetic as fold;
    for (expression, expected) in [
        ("0.1 + 0.2", "0.30000000000000004"),
        ("(9007199254740993 + 1) - 9007199254740993", "0"),
        ("2+3*4", "14"),
        ("(2+3)*4", "20"),
        ("-5 mod 2", "-1"),
        ("5 mod -2", "1"),
        ("-0 * 1", "0"),
        ("7 div 4", "1.75"),
        ("' 6 ' div 2", "3"),
        ("number(7 div 4)", "1.75"),
    ] {
        assert_eq!(fold(expression).as_deref(), Some(expected), "{expression}");
        assert_eq!(
            execute(
                &ordinary("1.0", expression, false),
                &input("<r/>"),
                "legacy",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    for expression in [
        "1 div 3",
        "1 div 0",
        "source div 2",
        "1e2 + 1",
        "'bad' + 1",
        "7",
        "170141183460469231731687303715884105727 * 2",
    ] {
        assert_eq!(fold(expression), None, "{expression}");
    }
    for (version, expected) in [("1.0", "1"), ("3.0", "0")] {
        assert_eq!(
            execute(
                &ordinary(version, "round(0.49999999999999999 + 0)", false),
                &input("<r/>"),
                "compound",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    let compiled = ordinary("1.0", "9007199254740993 + 1", false);
    assert!(
        execute(
            &compiled,
            &input("<r/>"),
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
            &input("<r/>"),
            "limit",
            &mut InvocationControl::new(CancellationToken::new(), limits)
        )
        .unwrap_err()
        .contains("FXCT0002")
    );
    assert_eq!(
        execute(
            &compiled,
            &input("<r/>"),
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "9007199254740992"
    );
    assert_eq!(
        execute(
            &ordinary("1.0", "number(r/n)=(9007199254740993 * 1)", false),
            &input("<r><n>9007199254740992</n></r>"),
            "existing-comparison-consumer",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "true"
    );
    assert_eq!(
        program("1.0", "2*3+4").unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn b16_c05_remaining_arithmetic_consumers() {
    let mut mismatches = Vec::new();
    for scope in ["global", "local"] {
        for version in ["3.0", "1.0"] {
            let binding = r#"<xsl:variable name="v" select="9007199254740993 + 1"/>"#;
            let (global, local) = if scope == "global" {
                (binding, "")
            } else {
                ("", binding)
            };
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/>{global}<xsl:template match="/">{local}<xsl:value-of select="$v"/></xsl:template></xsl:stylesheet>"#
            );
            let style = Document::from_parsed(
                parse_document(
                    "urn:b16-c05:style",
                    xml.as_bytes(),
                    super::super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            let compiled = compile_stylesheet(&style).unwrap();
            let actual = execute(
                &compiled,
                &input("<r/>"),
                "binding",
                &mut InvocationControl::unbounded(),
            );
            eprintln!("B16-C05\t{scope}\t{version}\tactual={actual:?}");
            if version == "3.0" {
                assert_eq!(actual.unwrap(), "9007199254740994");
            } else if actual.as_deref() != Ok("9007199254740992") {
                mismatches.push((scope, actual));
            }
        }
    }
    for version in ["3.0", "1.0"] {
        let compiled = ordinary(version, "(9007199254740993 + 1) = 9007199254740993", false);
        let actual = execute(
            &compiled,
            &input("<r/>"),
            "comparison",
            &mut InvocationControl::unbounded(),
        );
        eprintln!("B16-C05\tcomparison\t{version}\tactual={actual:?}");
        if version == "3.0" {
            assert_eq!(actual.unwrap(), "false");
        } else if actual.as_deref() != Ok("true") {
            mismatches.push(("comparison", actual));
        }
    }
    assert!(
        mismatches.is_empty(),
        "legacy constant numeric consumers retain exact arithmetic: {mismatches:?}"
    );
}

fn binding_program(version: &str, globals: &str, body: &str) -> StylesheetProgram {
    let xml = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:xs="http://www.w3.org/2001/XMLSchema" version="{version}"><xsl:output method="text"/>{globals}<xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
    );
    let style = Document::from_parsed(
        parse_document(
            "urn:b16-c05:bindings",
            xml.as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    compile_stylesheet(&style).unwrap()
}

#[test]
fn b16_c05_binding_types_scope_and_controls() {
    use crate::xdm::atomic_value_experiment::BuiltinAtomicType;
    use crate::xslt::golden_semantics_experiment::GlobalBindingDefault;
    let globals = r#"<xsl:variable name="v" select="9007199254740993 + 1"/>"#;
    let body = r#"<xsl:value-of select="$v"/><xsl:text>|</xsl:text><xsl:for-each select="r/n"><xsl:variable name="v" select="2*3"/><xsl:value-of select="$v"/></xsl:for-each><xsl:text>|</xsl:text><xsl:value-of select="$v"/>"#;
    for (version, kind, expected) in [
        (
            "1.0",
            BuiltinAtomicType::Double,
            "9007199254740992|6|9007199254740992",
        ),
        (
            "3.0",
            BuiltinAtomicType::Integer,
            "9007199254740994|6|9007199254740994",
        ),
    ] {
        let compiled = binding_program(version, globals, body);
        let GlobalBindingDefault::Atomic(value) = &compiled.global_bindings[0].default else {
            panic!("static atomic expected");
        };
        assert_eq!(value.atomic_type(), kind);
        assert_eq!(
            execute(
                &compiled,
                &input("<r><n/></r>"),
                "scope",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn b16_c05_signed_zero_and_downstream_controls() {
    use crate::xdm::atomic_value_experiment::BuiltinAtomicType;
    use crate::xslt::golden_semantics_experiment::GlobalBindingDefault;
    let globals = r#"<xsl:variable name="v" select="9007199254740993 + 1"/>"#;
    let zero = binding_program(
        "1.0",
        r#"<xsl:variable name="v" select="-0 * 1"/>"#,
        r#"<xsl:value-of select="$v"/>"#,
    );
    let GlobalBindingDefault::Atomic(value) = &zero.global_bindings[0].default else {
        panic!("atomic zero");
    };
    assert_eq!(value.atomic_type(), BuiltinAtomicType::Double);
    assert!(value.lexical().parse::<f64>().unwrap().is_sign_negative());
    assert_eq!(
        execute(
            &zero,
            &input("<r/>"),
            "zero",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "0"
    );
    let compiled = binding_program("1.0", globals, r#"<xsl:value-of select="number($v)"/>"#);
    assert_eq!(
        execute(
            &compiled,
            &input("<r/>"),
            "downstream",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "9007199254740992"
    );
    assert!(
        execute(
            &compiled,
            &input("<r/>"),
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
            &input("<r/>"),
            "limit",
            &mut InvocationControl::new(CancellationToken::new(), limits)
        )
        .unwrap_err()
        .contains("FXCT0002")
    );
    assert_eq!(
        execute(
            &compiled,
            &input("<r/>"),
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "9007199254740992"
    );
}

#[test]
fn b16_c05_explicit_type_remains_exact() {
    use crate::xdm::atomic_value_experiment::BuiltinAtomicType;
    use crate::xslt::golden_semantics_experiment::GlobalBindingDefault;
    let typed = binding_program(
        "1.0",
        r#"<xsl:variable name="v" as="xs:integer" select="xs:integer('7')"/>"#,
        r#"<xsl:value-of select="$v"/>"#,
    );
    let GlobalBindingDefault::Atomic(value) = &typed.global_bindings[0].default else {
        panic!("typed atomic");
    };
    assert_eq!(value.atomic_type(), BuiltinAtomicType::Integer);
}

#[test]
fn b16_c05_supplied_parameter_and_comparison_controls() {
    use crate::runtime::golden_runtime_experiment::runtime_context::InvocationParameter;
    use crate::runtime::golden_runtime_experiment::{
        MultipleMatchPolicy, execute_program_with_parameters,
    };
    use crate::xdm::atomic_value_experiment::AtomicValue;
    let compiled = binding_program(
        "1.0",
        r#"<xsl:param name="p" select="9007199254740993 + 1"/>"#,
        r#"<xsl:value-of select="$p"/>"#,
    );
    assert_eq!(
        execute(
            &compiled,
            &input("<r/>"),
            "default",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "9007199254740992"
    );
    let parameters = std::collections::BTreeMap::from([(
        "p".to_owned(),
        InvocationParameter {
            value: AtomicValue::string("host").into(),
            tunnel: false,
        },
    )]);
    let mut control = InvocationControl::unbounded();
    let result = execute_program_with_parameters(
        &compiled,
        &input("<r/>"),
        &parameters,
        MultipleMatchPolicy::UseLast,
        "override",
        &mut control,
    )
    .unwrap();
    assert_eq!(
        crate::runtime::golden_runtime_experiment::serialize_xml(
            &result,
            &compiled.output,
            "override",
            65536,
            &mut control
        )
        .unwrap(),
        "host"
    );
    for (expression, expected) in [
        ("(9007199254740993 + 1) != 9007199254740993", "false"),
        ("(9007199254740993 + 1) &lt;= 9007199254740993", "true"),
        ("0.1 + 0.2 = 0.3", "false"),
        ("'1' = '01'", "false"),
    ] {
        let compiled = ordinary("1.0", expression, false);
        assert_eq!(
            execute(
                &compiled,
                &input("<r/>"),
                "comparison",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn b16_c05_numeric_string_conversion_preserves_storage_and_strings() {
    for (globals, body, expected) in [
        (
            "",
            r#"<xsl:variable name="v" select="-0 * 1"/><xsl:value-of select="$v"/>"#,
            "0",
        ),
        (
            r#"<xsl:variable name="v" select="'-0'"/>"#,
            r#"<xsl:value-of select="$v"/>"#,
            "-0",
        ),
        (
            r#"<xsl:variable name="v" select="-0 * 1"/><xsl:variable name="s"><xsl:value-of select="$v"/></xsl:variable>"#,
            r#"<xsl:value-of select="$s"/>"#,
            "0",
        ),
    ] {
        let compiled = binding_program("1.0", globals, body);
        assert_eq!(
            execute(
                &compiled,
                &input("<r/>"),
                "conversion",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn selected_b16_two_integer_arithmetic() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("2*3", "6"),
            ("3+6", "9"),
            ("6 div 2", "3"),
            ("5 mod 2", "1"),
            ("-5 mod 2", "-1"),
            ("5 mod -2", "1"),
            ("-2*-3", "6"),
            ("-3+6", "3"),
            ("1 div 2", "0.5"),
            ("-0 * 1", "0"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "finite",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "+1*2",
            "1 div 3",
            "r*2",
            "$v+1",
            "2*3+4",
            "(2*3)",
            "2.5*2",
            "2147483648*1",
            "2*3 = 6",
            "floor(2*3)",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    let compiled = program("3.0", "5 mod 2").unwrap();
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
fn selected_b16_literal_integral_equality() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("floor(1.9)=1", "true"),
            ("floor(-1.5)=-2", "true"),
            ("ceiling(1.1)=2", "true"),
            ("ceiling(-1.5)=-1", "true"),
            ("round(-1.5)=-1", "true"),
            ("round(-2.5)=-2", "true"),
            ("round(-0.5)=0", "true"),
            ("round(1.5)=1", "false"),
            ("round(9007199254740993)=9007199254740992", "true"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "integral-equality",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "floor(r/n)=1",
            "floor($v)=1",
            "floor(1+2)=3",
            "1=floor(1)",
            "floor(1)!=2",
            "round(round(1))=1",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    controls("round(-0.5)=0");
}

#[test]
fn b16_c06_boolean_number_token_boundaries() {
    use crate::xpath::constant_numeric_experiment::fold_boolean_number_equality;
    for expression in [
        "number(tr ue())=1",
        "nu mber(false())=0",
        "number(fal se())=0",
        "number(true())=0 1",
        "number(false())==0",
        "number(true())!=1",
        "number(true(1))=1",
        "number(true())=2",
        "number(true())=1junk",
        "number(true())=1\u{a0}",
        "number\u{b}(true())=1",
    ] {
        assert_eq!(
            fold_boolean_number_equality(expression),
            None,
            "{expression}"
        );
    }
    for version in ["1.0", "3.0"] {
        for expression in [
            "number(tr ue())=1",
            "nu mber(false())=0",
            "number(fal se())=0",
        ] {
            let stylesheet = input(&format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            ));
            let failure = compile_stylesheet(&stylesheet).unwrap_err();
            eprintln!("B16-C06 {version} {expression}: {failure:?}");
            assert_eq!(
                failure.code,
                if expression.starts_with("nu mber") {
                    "FXXP1019"
                } else {
                    "FXXP1001"
                }
            );
            assert_eq!(
                failure.category,
                crate::compile::golden_stylesheet_experiment::CompileCategory::Unsupported
            );
            assert_eq!(failure.location.resource, "urn:b16-c01:source");
        }
    }
}

#[test]
fn b16_c06_boolean_number_valid_forms() {
    use crate::xpath::constant_numeric_experiment::fold_boolean_number_equality;
    for boolean in [false, true] {
        for bit in [0, 1] {
            for expression in [
                format!("number({boolean}())={bit}"),
                format!("{bit}=number({boolean}())"),
                format!(" number \t( {boolean} ( ) ) \n= \r{bit} "),
            ] {
                let expected = boolean == (bit == 1);
                assert_eq!(fold_boolean_number_equality(&expression), Some(expected));
                for version in ["1.0", "3.0"] {
                    let compiled = ordinary(version, &expression, false);
                    assert_eq!(
                        execute(
                            &compiled,
                            &source(),
                            "boolean-number",
                            &mut InvocationControl::unbounded()
                        )
                        .unwrap(),
                        expected.to_string()
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b16_c06_refusal_is_preserved() {
    for version in ["1.0", "2.0", "3.0"] {
        for expression in [
            "number(tr ue())=1",
            "nu mber(false())=0",
            "number(fal se())=0",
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
fn b16_c06_boolean_number_controls() {
    let compiled = ordinary("1.0", "number(false()) = 0", false);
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
    assert_eq!(
        execute(
            &compiled,
            &source(),
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "true"
    );
}

#[test]
fn selected_b16_boolean_number_equality() {
    for version in ["1.0", "2.0", "3.0"] {
        for boolean in [false, true] {
            for bit in [0, 1] {
                for expression in [
                    format!("number({boolean}())={bit}"),
                    format!("{bit} = number ( {boolean} ( ) )"),
                ] {
                    let compiled = program(version, &expression).unwrap();
                    assert_eq!(
                        execute(
                            &compiled,
                            &source(),
                            "boolean-number",
                            &mut InvocationControl::unbounded()
                        )
                        .unwrap(),
                        (boolean == (bit == 1)).to_string()
                    );
                }
            }
        }
        for expression in [
            "number(true())=2",
            "number(true())!=0",
            "number(boolean(r))=1",
            "number($v)=1",
            "number(true())+1",
            "number(tr ue())=1",
            "nu mber(false())=0",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    controls("number(false())=0");
}

#[test]
fn selected_b16_integer_subtraction() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("1-2-3", "-4"),
            ("1-2", "-1"),
            ("7 - -3", "10"),
            ("-7 --3", "-4"),
            ("-7-3", "-10"),
            ("1--2", "3"),
            ("-0-0", "0"),
            ("2147483647 - -2147483648", "4294967295"),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source(),
                    "subtraction",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "--1-2",
            "r/n - n",
            "1.5-1",
            "(1-2)",
            "1 - +2",
            "2147483648-1",
            "- 1 - 2",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    assert_eq!(program("1.0", "$v-1").unwrap_err().code, "XPST0008");
    controls("-7 --3");
    let named = program("1.0", "r-n").unwrap();
    assert_eq!(
        execute(
            &named,
            &input("<r-n>kept</r-n>"),
            "hyphenated-name",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "kept"
    );
}

#[test]
fn selected_b23_decimal_number_argument() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("number(1.75)", "1.75"),
            ("number(-1.25)", "-1.25"),
            ("number(-0.0)", "0"),
            ("number(0001.250)", "1.25"),
            ("number(9007199254740993.0)", "9007199254740992"),
            ("number( 0.125 )", "0.125"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "decimal-number",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
            controls(expression);
        }
        for excluded in [
            "number(.5)",
            "number(1.)",
            "number(+1.25)",
            "number(1.25e0)",
            "number(2147483648)",
            "number(1.25+1)",
            "number(number(1.25))",
            "number(r/*)",
        ] {
            assert_eq!(
                program(version, excluded).unwrap_err().category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
        let overflow = format!("number({}.0)", "9".repeat(400));
        assert_eq!(
            program(version, &overflow).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_b24_number_literal_product_quotient() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("number(7 div 4)", "1.75"),
            ("number(0.109375 * 16)", "1.75"),
            ("number(4 div 10000)", "0.0004"),
            ("number(0.0001 * 4)", "0.0004"),
            ("number(-7 div 4)", "-1.75"),
            ("number(7 div -4)", "-1.75"),
            ("number(-0 * 7)", "0"),
            ("number(9007199254740993 * 1)", "9007199254740992"),
            ("number(0.5 * 2)", "1"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression)
                        .unwrap_or_else(|error| panic!("{expression}: {error:?}")),
                    &source(),
                    "literal-number-arithmetic",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            controls(expression);
        }
        for expression in [
            "number(.5 * 2)",
            "number(1 div 0)",
            "number(1 div 3)",
            "number(1+2)",
            "number(5 mod 2)",
            "number(2 * 3 * 4)",
            "number((2 * 3))",
            "number(r * 2)",
            "number($v * 2)",
            "number(number(2) * 3)",
            "number(1e2 * 2)",
            "number('2' * 3)",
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
fn selected_b24_constant_number_arithmetic_equality() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("(number(1.75) = (7 div 4))", "true"),
            ("(number(1.75) = (0.109375 * 16))", "true"),
            ("(number(2) = (7 div 4))", "false"),
            ("(number(-1.75) = (-7 div 4))", "true"),
            ("(number(-0) = (0 * 4))", "true"),
            (
                "(number(9007199254740993) = (9007199254740992 * 1))",
                "true",
            ),
            ("(number(0.0004) = (4 div 10000))", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "constant-number-equality",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            controls(expression);
        }
        for expression in [
            "(number(r/k) = (7 div 4))",
            "(number($v) = (7 div 4))",
            "(number(1) != (7 div 4))",
            "(number(1) = (r div 4))",
            "(number(1) = (7 div 0))",
            "(number(1) = (1 div 3))",
            "(number(1) = (2 + 3))",
            "(number(1) = (2 * 3 * 4))",
            "((number(1) = (2 * 3)))",
            "((2 * 3) = number(6))",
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
fn selected_b24_constant_modulo_conjunction() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            (
                "(5 mod 2 = 1) and (5 mod -2 = 1) and (-5 mod 2 = -1) and (-5 mod -2 = -1)",
                "true",
            ),
            ("(5 mod 2 = 0) and (5 mod -2 = 1)", "false"),
            ("(5 mod 2 = 1) and (-5 mod 2 = 1)", "false"),
            (
                "(-2147483648 mod -1 = 0) and (2147483647 mod 2 = 1)",
                "true",
            ),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "modulo-conjunction",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            controls(expression);
        }
        let boundary = vec!["(5 mod 2 = 1)"; 16].join(" and ");
        assert_eq!(
            execute(
                &program(version, &boundary).unwrap(),
                &source(),
                "boundary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "true"
        );
        for excluded in [
            vec!["(5 mod 2 = 1)"; 17].join(" and "),
            "(5 mod 0 = 0) and (5 mod 2 = 1)".to_owned(),
            "(5.5 mod 2 = 1) and (5 mod 2 = 1)".to_owned(),
            "(2147483648 mod 2 = 0) and (5 mod 2 = 1)".to_owned(),
            "(r mod 2 = 1) and (5 mod 2 = 1)".to_owned(),
            "(5 mod 2 = 1) or (5 mod 2 = 1)".to_owned(),
            "(5 mod 2 != 1) and (5 mod 2 = 1)".to_owned(),
            "((5 mod 2 = 1)) and (5 mod 2 = 1)".to_owned(),
            "(5 div 2 = 1) and (5 mod 2 = 1)".to_owned(),
        ] {
            assert_eq!(
                program(version, &excluded).unwrap_err().category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn b34_legacy_variable_arithmetic_uses_xpath_whitespace_and_sign() {
    for (value, expected) in [
        ("+2", "NaN"),
        ("&#160;2&#160;", "NaN"),
        ("&#x2003;2", "NaN"),
        ("&#x9;2&#xA;", "3"),
        ("-2", "-1"),
    ] {
        let globals = format!(r#"<xsl:variable name="v" select="'{value}'"/>"#);
        let body = r#"<xsl:value-of select="1 + $v"/>"#;
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/>{globals}<xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
        );
        for compiled in [
            binding_program("1.0", &globals, body),
            selected(&[(PRINCIPAL, &xml)]).unwrap(),
        ] {
            assert_eq!(
                execute(
                    &compiled,
                    &input("<r/>"),
                    "numeric",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{value}"
            );
        }
    }
}

#[test]
fn b34_variable_difference_uses_shared_legacy_arithmetic() {
    let source = input("<doc/>");
    for version in ["1.0", "2.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="text"/>
        <xsl:variable name="a-b" select="20"/>
        <xsl:variable name="s" select="'+2'"/>
        <xsl:template match="doc">
            <xsl:variable name="v" select="'60'"/>
            <xsl:value-of select="$v - $a-b"/>|<xsl:value-of select="$a-b&#x9;-  $v"/>|<xsl:value-of select="$s - $v"/>|<xsl:value-of select="$a-b"/>
        </xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        let run =
            |control: &mut InvocationControl| execute(&compiled, &source, "difference", control);
        assert!(
            run(&mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::XPathOperation, 0))
            .unwrap_err()
            .contains("FXCT0001")
        );
        let mut limits = WorkLimits::unbounded();
        limits.result_nodes = 0;
        assert!(
            run(&mut InvocationControl::new(
                CancellationToken::new(),
                limits
            ))
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert_eq!(
            run(&mut InvocationControl::unbounded()).unwrap(),
            "40|-40|NaN|20"
        );
        for refused in [
            "$v - $missing",
            "$missing - $v",
            "$v - $p:x",
            "$v - $v - $v - $v - $v - $v - $v - $v - $v",
            "($v - $v)",
            "$v + $v",
            "$v -$v",
            "$v&#160;- $v",
        ] {
            let bad = xml.replace("$v - $a-b", refused);
            assert_eq!(
                selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{refused}"
            );
        }
    }
}

#[test]
fn b34_additive_chains_preserve_shared_precedence_and_focus() {
    let source = input("<doc><n2>3</n2><n2>9</n2><n-1>4</n-1></doc>");
    for version in ["1.0", "2.0", "3.0"] {
        let compile = |expr: &str| {
            let xml = format!(
                r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
                <xsl:output method="text"/><xsl:variable name="v" select="10"/>
                <xsl:template match="doc"><xsl:value-of select="{expr}"/></xsl:template></xsl:stylesheet>"#
            );
            selected(&[(PRINCIPAL, &xml)])
        };
        for (expr, expected) in [
            ("1 + 2 + 3", "6"),
            ("1+2+3+4+5+6+7+8", "36"),
            ("30-9-7-4", "10"),
            ("n2+3+$v+7+n2", "26"),
            ("100-n2 -4-n2 -1-11", "78"),
            ("$v*5-4*n2+n2*n2 -n2*3", "38"),
            ("$v - $v - $v", "-10"),
            ("2+n-1+3", "9"),
            ("missing+1+2", "NaN"),
            ("2147483647*2147483647+1-2147483647*2147483647", "0"),
        ] {
            let compiled = compile(expr).unwrap_or_else(|e| panic!("{expr}: {e:?}"));
            let run =
                |control: &mut InvocationControl| execute(&compiled, &source, "chain", control);
            let mut full = InvocationControl::unbounded();
            assert_eq!(run(&mut full).unwrap(), expected, "{expr}");
            let work = full.consumed(WorkDomain::XPathOperation);
            if work > 0 {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_operations = work - 1;
                assert!(
                    run(&mut InvocationControl::new(
                        CancellationToken::new(),
                        limits
                    ))
                    .unwrap_err()
                    .contains("FXCT0002")
                );
                assert!(
                    run(&mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathOperation, 0))
                    .unwrap_err()
                    .contains("FXCT0001")
                );
            }
            assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), expected);
        }
        for expr in [
            "1+2+3+4+5+6+7+8+9",
            "2+n2-1+3",
            "1+(2+3)",
            "2+3 div 4+5",
            "2+3*4*5+6",
            "1+2+$missing",
            "1+2+@a",
            "1+2+r/a",
            "1+2+2147483648",
            "1+2+-3",
        ] {
            assert_eq!(
                compile(expr).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expr}"
            );
        }
    }
}

#[test]
fn selected_local_integer_preserves_numeric_position() {
    let source = input("<doc><item>a</item><item>b</item></doc>");
    let sheet = |literal: &str| {
        format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/><xsl:template match="doc">
    <xsl:variable name="n" select="{literal}"/><xsl:variable name="frag">2</xsl:variable>
    <xsl:value-of select="item[$n]"/>|<xsl:value-of select="item[$frag]"/>|<xsl:value-of select="$n"/>
    </xsl:template></xsl:stylesheet>"#
        )
    };
    for (literal, expected) in [
        ("2", "b|a|2"),
        ("000000000000002", "b|a|2"),
        ("999999999999999", "|a|999999999999999"),
    ] {
        let xml = sheet(literal);
        assert_eq!(
            execute(
                &compiler_program(&xml, false),
                &source,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        source_arithmetic::measured_controls(
            &compiler_program(&xml, true),
            &source,
            expected,
            &[WorkDomain::XPathOperation, WorkDomain::ResultNode],
        );
    }
    for literal in ["0", "00", "2.0", "-2", "+2", "2*1", "0000000000000002"] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(literal))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{literal}"
        );
    }
    let future = sheet("2").replace("1.0", "2.0");
    assert_eq!(
        selected(&[(PRINCIPAL, &future)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
    let dup = sheet("2").replace("name=\"frag\"", "name=\"n\"");
    assert_eq!(selected(&[(PRINCIPAL, &dup)]).unwrap_err().code, "FXST0017");
    let content = sheet("2").replace("select=\"2\"/>", "select=\"2\">3</xsl:variable>");
    assert!(selected(&[(PRINCIPAL, &content)]).is_err());
}
