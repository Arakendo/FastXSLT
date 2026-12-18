use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

#[path = "selected_literal_string_tests.rs"]
mod literal_strings;

#[path = "selected_value_breadth_tests/node_set_comparison_tests.rs"]
mod node_set_comparisons;
#[path = "selected_value_breadth_tests/template_focus_tests.rs"]
mod template_focus;

#[path = "selected_value_breadth_tests/context_string_tests.rs"]
mod context_strings;
#[path = "selected_value_breadth_tests/finite_arithmetic_tests.rs"]
mod finite_arithmetic;
#[path = "selected_value_breadth_tests/nonfinite_number_tests.rs"]
mod nonfinite_numbers;
#[path = "selected_value_breadth_tests/numbering_format_tests.rs"]
mod numbering_formats;
#[path = "selected_value_breadth_tests/numeric_string_tests.rs"]
mod numeric_strings;
#[path = "selected_value_breadth_tests/source_name_tests.rs"]
mod source_names;
#[path = "selected_value_breadth_tests/source_number_tests.rs"]
mod source_numbers;
#[path = "selected_value_breadth_tests/source_string_tests.rs"]
mod source_strings;
#[path = "selected_value_breadth_tests/source_sum_tests.rs"]
mod source_sums;

#[test]
fn selected_literal_boolean_shared_reference_pins_truth_and_arity() {
    use crate::xpath::constant_boolean_experiment::{BooleanParseFailure, evaluate, parse};
    for (expression, expected) in [
        ("boolean('')", false),
        ("boolean('0')", true),
        ("boolean('false')", true),
        ("not('')", true),
        ("not('0')", false),
        ("boolean(0)", false),
        ("boolean(-0)", false),
        ("boolean(1)", true),
        ("boolean(-1)", true),
        ("not(0)", true),
    ] {
        assert_eq!(
            evaluate(
                &parse(expression).unwrap(),
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    for expression in ["boolean()", "not()", "boolean(0,1)", "not('',0)"] {
        assert_eq!(
            parse(expression).unwrap_err(),
            BooleanParseFailure::InvalidArity
        );
        for version in ["1.0", "2.0", "3.0"] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

fn program(version: &str, expression: &str) -> Result<StylesheetProgram, ExecutionFailure> {
    selected(&[(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
        ),
    )])
}

#[test]
fn selected_value_literal_boolean_pairs_preserve_truth_and_short_circuit() {
    use crate::xpath::constant_boolean_experiment::{evaluate, parse};
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("'foo' and 'fop'", "true"),
            ("'1' and '0'", "true"),
            ("'false' and '0'", "true"),
            ("0 or ''", "false"),
            ("'' or 1", "true"),
            ("'0' and 0", "false"),
            ("0 and 'x'", "false"),
            ("1 or ''", "true"),
            ("-2147483648 and 2147483647", "true"),
            ("-0 or 0", "false"),
            ("'雪' and ' '", "true"),
            ("'&#xA0;' or ''", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "literal-pair",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
        for expression in [
            "0 or r",
            "0 or $missing",
            "0 or unknown()",
            "1 and 0.5",
            "2147483648 or ''",
            "(1 or '')",
            "1 or '' and 0",
            "1 and true()",
            "'a or b' and 'c'",
            "'a' and 'b and c'",
            "'a=b' or ''",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{version}: {expression}"
            );
        }
    }
    for (expression, expected, charges) in [
        ("0 and 1", false, 2),
        ("1 and 0", false, 3),
        ("1 or 0", true, 2),
        ("0 or 1", true, 3),
    ] {
        let mut control = InvocationControl::unbounded();
        assert_eq!(
            evaluate(&parse(expression).unwrap(), &mut control).unwrap(),
            expected
        );
        assert_eq!(control.consumed(WorkDomain::XPathOperation), charges);
    }
    controls("'0' and 0");
}

#[test]
fn selected_value_mixed_boolean_equality_preserves_conversion_precedence() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("true()='0'", "true"),
            ("'0'=true()", "true"),
            ("false()=''", "true"),
            ("''!=false()", "false"),
            ("false()='false'", "false"),
            ("true()=' '", "true"),
            ("true()='雪'", "true"),
            ("true()=2", "true"),
            ("2!=true()", "false"),
            ("false()=0", "true"),
            ("-0=false()", "true"),
            ("false()!=-2147483648", "true"),
            ("2147483647=true()", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "mixed-boolean",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
        for expression in [
            "true()=0.5",
            "true()=2147483648",
            "true()=+1",
            "true()=$missing",
            "true()=r",
            "not(true()='0')",
            "true()='a=b'",
            "true()='(x)'",
            "true()&lt;1",
            "true()='x' or false()",
            "true(1)='x'",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{version}: {expression}"
            );
        }
    }
    controls("true()='0'");
}

#[test]
fn selected_value_numeric_string_equality_uses_repaired_conversion() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("1='001'", "true"),
            ("'001'=1", "true"),
            ("1!='001'", "false"),
            ("-1=' &#x9;-1&#xD;&#xA;'", "true"),
            ("0='-0.0'", "true"),
            ("1='1.'", "true"),
            ("1='1.0'", "true"),
            ("1='.1'", "false"),
            ("1='&#xA0;1&#xA0;'", "false"),
            ("'&#x2003;1'!=1", "true"),
            ("0=''", "false"),
            ("0!=''", "true"),
            ("0='abc'", "false"),
            ("1='+1'", "false"),
            ("1='1e0'", "false"),
            ("1='1 0'", "false"),
            ("-2147483648='-2147483648'", "true"),
            ("2147483647='2147483647'", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "numeric-string",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
        for expression in [
            "1.0='1'",
            "2147483648='2147483648'",
            "1='a=b'",
            "1='(1)'",
            "1=string('1')",
            "1='1' and true()",
            "1&lt;'2'",
            "r='1'",
            "1=$missing",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{version}: {expression}"
            );
        }
    }
    controls("1='001'");
}

#[test]
fn selected_value_ordered_strings_use_numeric_not_lexical_order() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("'2'&gt;'1'", "true"),
            ("'10'&lt;'2'", "false"),
            ("'2'&lt;='02'", "true"),
            ("'02'&gt;='2'", "true"),
            ("'2'&gt;'02'", "false"),
            ("'-2'&lt;'-1'", "true"),
            ("'.1'&lt;'1.'", "true"),
            ("' &#x9;2&#xA;'&gt;'1'", "true"),
            ("'&#xA0;2'&gt;'1'", "false"),
            ("'2'&gt;='1&#x2003;'", "false"),
            ("''&lt;'1'", "false"),
            ("'a'&lt;='b'", "false"),
            ("'NaN'&gt;'0'", "false"),
            ("'Infinity'&gt;='0'", "false"),
            ("'+1'&lt;'2'", "false"),
            ("'1e0'&lt;'2'", "false"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "string-order",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
        for expression in [
            "'1'&lt;2",
            "1&lt;'2'",
            "true()&lt;false()",
            "'1'&lt;'2'&lt;'3'",
            "'1'&lt;string('2')",
            "'1'&lt;r",
            "'1'&lt;$missing",
            "'1'&lt;'2' and true()",
            "'(1)'&lt;'2'",
            "'1&lt;2'&lt;'3'",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{version}: {expression}"
            );
        }
    }
    controls("'2'&gt;'1'");
}

#[test]
fn selected_value_literal_boolean_conversions_reuse_shared_scalar() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("boolean('')", "false"),
            ("boolean('0')", "true"),
            ("boolean('false')", "true"),
            ("not('')", "true"),
            ("not('0')", "false"),
            ("boolean(0)", "false"),
            ("boolean(-0)", "false"),
            ("boolean(1)", "true"),
            ("boolean(-1)", "true"),
            ("not(0)", "true"),
            ("boolean(-2147483648)", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "literal-boolean",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "boolean(+1)",
            "boolean(2147483648)",
            "boolean(0.5)",
            "not(1 div 0)",
            "boolean(xs:string('x'))",
            "boolean('x') or true()",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    controls("not(0)");
}

#[test]
fn selected_value_numeric_literals_preserve_xpath10_double_formatting() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("1 + 1 + 1", "3"),
            ("1", "1"),
            (".1", "0.1"),
            ("-.1", "-0.1"),
            ("-0", "0"),
            ("-0.0", "0"),
            ("9876543210", "9876543210"),
            ("9.87654321012345", "9.87654321012345"),
            ("9007199254740993", "9007199254740992"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "numeric-value",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        // The shared formatter does not yet admit trailing-dot numerals.
        for expression in ["1.", "+1", "1e2", "NaN()", "1.2.3", "- 1", "1 div 3"] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    controls(".1");
}

#[test]
fn selected_value_integer_comparisons_share_scalar_semantics() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("1=1", "true"),
            ("1!=1", "false"),
            ("1!=2", "true"),
            ("1&gt;2", "false"),
            ("2&gt;1", "true"),
            ("1&lt;2", "true"),
            ("2&lt;1", "false"),
            ("1&gt;=1", "true"),
            ("1&lt;=1", "true"),
            ("0=-0", "true"),
            ("-2147483648&lt;2147483647", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "integer-comparison",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in ["1.0='1'", "1==1", "1=", "1=1 and true()", "r=1"] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    controls("1=1");
}

#[test]
fn selected_string_comparisons_after_b09_c01_preserve_text() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("'ace'!='ace'", "false"),
            ("'ace'!='abc'", "true"),
            ("'H'!=' H'", "true"),
            ("'H'!='H '", "true"),
            ("''=''", "true"),
            ("'0'='00'", "false"),
            ("'0'!='00'", "true"),
            ("'1'=' 1 '", "false"),
            ("'雪'='雪'", "true"),
            ("'é'='e\u{301}'", "false"),
            ("&quot;abc&quot;='abc'", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "string-comparison",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
        for expression in [
            "'1'=1.0",
            "'a'&lt;string('b')",
            "'a=b'='a=b'",
            "'(a)'='(a)'",
            "'a'='a' or true()",
            "'a'=$missing",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    controls("'0'='00'");
}

#[test]
fn b09_c01_string_equality_correctness_witness() {
    use crate::xpath::constant_boolean_experiment::{evaluate, parse_literal_comparison};
    let expression = "'0'='00'";
    assert!(
        !evaluate(
            &parse_literal_comparison(expression).unwrap(),
            &mut InvocationControl::unbounded()
        )
        .unwrap()
    );
    let xml = br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="'0'='00'"/></xsl:template></xsl:stylesheet>"#;
    let document = Document::from_parsed(
        parse_document("urn:b09-c01", xml, super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let ordinary = compile_stylesheet(&document).unwrap();
    assert_eq!(
        execute(
            &ordinary,
            &source(),
            "b09-c01",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "false"
    );
}

#[test]
fn b10_numeric_string_xml_whitespace_preflight() {
    use crate::xpath::constant_boolean_experiment::fold_xpath10_mixed_equality;
    let expression = "1='\u{a0}1\u{a0}'";
    let folded = fold_xpath10_mixed_equality(expression);
    let xml = br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="1='&#xA0;1&#xA0;'"/></xsl:template></xsl:stylesheet>"#;
    let document = Document::from_parsed(
        parse_document("urn:b10-whitespace", xml, super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let ordinary = compile_stylesheet(&document).unwrap();
    let output = execute(
        &ordinary,
        &source(),
        "b10-whitespace",
        &mut InvocationControl::unbounded(),
    )
    .unwrap();
    assert_eq!((folded, output.as_str()), (Some(false), "false"));
}

#[test]
fn b11_number_function_whitespace_preflight() {
    use crate::xpath::constant_numeric_experiment::fold_number_conversion;
    let folded = fold_number_conversion("number('\u{a0}1\u{a0}')");
    let outputs: Vec<_> = ["1.0", "3.0"].into_iter().map(|version| {
        let xml = format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="number('&#xA0;1&#xA0;')"/></xsl:template></xsl:stylesheet>"#);
        let document = Document::from_parsed(parse_document("urn:b11-number",
            xml.as_bytes(), super::super::super::XML_LIMITS).unwrap()).unwrap();
        execute(&compile_stylesheet(&document).unwrap(), &source(), "b11-number",
            &mut InvocationControl::unbounded()).unwrap()
    }).collect();
    assert_eq!(
        (folded, outputs),
        (
            Some("NaN".to_owned()),
            vec!["NaN".to_owned(), "NaN".to_owned()]
        )
    );
}

#[test]
fn selected_literal_starts_with_preserves_strings_and_scope() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("starts-with('ENCYCLOPEDIA','ENCY')", "true"),
            ("starts-with('ENCYCLOPEDIA','ency')", "false"),
            ("starts-with('ab','abc')", "false"),
            ("starts-with('abc','bc')", "false"),
            ("starts-with('abc','')", "true"),
            ("starts-with('','')", "true"),
            ("starts-with('','x')", "false"),
            ("starts-with('true()','tr')", "true"),
            ("starts-with('a,b','a,')", "true"),
            ("starts-with('雪😀x','雪😀')", "true"),
            ("starts-with('é','e\u{301}')", "false"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "literal-prefix",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
        for expression in [
            "starts-with(r/@*,'x')",
            "starts-with($x,'x')",
            "starts-with(.,'x')",
            "starts-with(1,'1')",
            "starts-with(true(),'tr')",
            "starts-with()",
            "starts-with('x')",
            "starts-with('x','x','uri')",
            "starts-with(string('x'),'x')",
            "fn:starts-with('x','x')",
            "starts-with('x','x') or true()",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{version}: {expression}"
            );
        }
    }
    controls("starts-with('雪😀x','雪😀')");
}

#[test]
fn selected_literal_number_preserves_policy_precision_and_scope() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("number(2)", "2"),
            ("number('-3')", "-3"),
            ("number('')", "NaN"),
            ("number('abc')", "NaN"),
            ("number('+1')", "NaN"),
            ("number('1e0')", "NaN"),
            ("number('INF')", "NaN"),
            ("number('NaN')", "NaN"),
            ("number('9007199254740993')", "9007199254740992"),
            ("number('-9007199254740993')", "-9007199254740992"),
            ("number('-abc')", "NaN"),
            ("number('&#xA0;1')", "NaN"),
            ("number(' 001.25 ')", "1.25"),
            ("number(-0)", "0"),
            ("number(-2147483648)", "-2147483648"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "literal-number",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
        for expression in [
            "number(@a)",
            "number(..)",
            "number(r/*)",
            "number(true())",
            "number(number(1))",
            "number(1+1)",
            "number(1,2)",
            "number(2147483648)",
            "number('.1')",
            "number('1.')",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{version}: {expression}"
            );
        }
    }
    controls("number('9007199254740993')");
}

#[test]
fn b11_number_profile_and_double_preflight() {
    let actual: Vec<_> = [
        ("1.0", "number('+1')"),
        ("1.0", "number('9007199254740993')"),
        ("3.0", "number('+1')"),
    ].into_iter().map(|(version, expression)| {
        let xml = format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#);
        let document = Document::from_parsed(parse_document("urn:b11-number-profile",
            xml.as_bytes(), super::super::super::XML_LIMITS).unwrap()).unwrap();
        execute(&compile_stylesheet(&document).unwrap(), &source(), "b11-number-profile",
            &mut InvocationControl::unbounded()).unwrap()
    }).collect();
    // Ordinary compilation remains the modern processor even with declared
    // version 1.0. Do not use that declaration as a strict processor selector.
    assert_eq!(actual, ["1", "9007199254740992", "1"]);
}

#[test]
fn selected_boolean_literal_comparisons_use_shared_value_semantics() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("true()=true()", "true"),
            ("true()=false()", "false"),
            ("false()=false()", "true"),
            ("false()!=true()", "true"),
            ("true()!=false()", "true"),
            ("false()!=false()", "false"),
            ("not(false() = false())", "false"),
            ("not(true() = false())", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "boolean-comparison",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
        for expression in [
            "true()=0.5",
            "false()=string('')",
            "true()&lt;false()",
            "not(not(true()=false()))",
            "true()=false() and true()",
            "true(1)=true()",
            "true()=$missing",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    controls("true()=false()");
}

fn source() -> Document {
    Document::from_parsed(
        parse_document(
            "urn:value-source",
            b"<r><group><a id='first'>one</a><a id='second'>two</a></group></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

fn controls(expression: &str) {
    let compiled = program("2.0", expression).unwrap();
    let input = source();
    let mut measured = InvocationControl::unbounded();
    let expected = execute(&compiled, &input, "measure", &mut measured).unwrap();
    let required = measured.consumed(WorkDomain::ResultNode);
    assert!(required > 0);
    for budget in [required - 1, required] {
        let mut limits = WorkLimits::unbounded();
        limits.result_nodes = budget;
        let result = execute(
            &compiled,
            &input,
            "limited",
            &mut InvocationControl::new(CancellationToken::new(), limits),
        );
        if budget == required {
            assert_eq!(result.unwrap(), expected);
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
    }
    let cancellation_domain = if matches!(
        expression,
        "not(0)"
            | "1=1"
            | "'0'='00'"
            | "true()=false()"
            | "true()='0'"
            | "1='001'"
            | "'2'&gt;'1'"
            | "'0' and 0"
    ) {
        WorkDomain::XPathOperation
    } else if expression.starts_with("./") {
        WorkDomain::XPathNodeVisit
    } else {
        WorkDomain::XsltInstruction
    };
    let consumed = measured.consumed(cancellation_domain);
    assert!(consumed > 0);
    let mut cancelled = InvocationControl::unbounded()
        .cancelling_on_charge(cancellation_domain, usize::from(consumed > 1));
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

#[test]
fn selected_value_explicit_relative_paths_preserve_first_node_and_views() {
    let input = Document::from_parsed(
        parse_document(
            "urn:relative-source",
            b"<r><group>  <a>one</a><a>two</a>tail</group><group><a>three</a></group></r>",
            super::super::super::XML_LIMITS,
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
            for (expression, expected) in [
                ("./a", "one|three|"),
                ("./a/text()", "one|three|"),
                ("./missing", "||"),
                ("./text()", if strip { "tail||" } else { "  ||" }),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{whitespace}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/group"><xsl:value-of select="{expression}"/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                assert_eq!(
                    execute(
                        &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                        &input,
                        "relative-value",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for expression in ["./a[1]", "./*", "./a/@*", "./a//b"] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    controls("./r/group/a");
}

#[test]
fn selected_value_constant_booleans_use_shared_semantics() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("true()", "true"),
            ("false()", "false"),
            ("true() and false()", "false"),
            ("true() or false()", "true"),
            ("not(true())", "false"),
            ("boolean(false())", "false"),
            ("(false() or true()) and not(false())", "true"),
            ("false() and true() or true()", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "value",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "boolean(1 + 1)",
            "not(1 div 0)",
            "true(1)",
            "true() and r",
            "false() or $missing",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    controls("true()");
    controls("not(false()) and boolean(true())");
}

#[test]
fn selected_value_child_attribute_paths_are_read_only_and_first_node() {
    let input = Document::from_parsed(parse_document("urn:attribute-values",
        br#"<r><top id="root"/><group><a xmlns:p="urn:p" p:id="omit"/><a id="one&amp;two"/><a id="later"/></group></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a/@id", "one&amp;two"),
            ("./a/@id", "one&amp;two"),
            ("/r/top/@id", "root"),
            ("/r/group/a/@id", "one&amp;two"),
            ("missing/@id", ""),
            ("r/top/@id", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="r/group"><xsl:value-of select="{expression}"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
            );
            assert_eq!(
                execute(
                    &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                    &input,
                    "attribute-value",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                format!("<out>{expected}</out>")
            );
        }
        for expression in ["a/@p:id", "a/@*", "a[1]/@id", "a//@id", "a/@id | b/@id"] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
    controls("./r/group/a/@id");
}

#[test]
fn selected_existing_boolean_path_condition_pins_truth_and_refusals() {
    let input = Document::from_parsed(
        parse_document(
            "urn:boolean-source",
            b"<r><empty/><zero>0</zero><false>false</false></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("boolean(r/empty)", "true"),
            ("boolean(r/zero)", "true"),
            ("boolean(r/false)", "true"),
            ("boolean(r/missing)", "false"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:choose><xsl:when test="{expression}">true</xsl:when><xsl:otherwise>false</xsl:otherwise></xsl:choose></xsl:template></xsl:stylesheet>"#
            );
            assert_eq!(
                execute(
                    &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                    &input,
                    "condition-oracle",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "boolean()",
            "boolean(r,r)",
            "boolean(p:r)",
            "boolean($missing)",
            "boolean(unknown())",
            "boolean(r[1])",
        ] {
            // Before value admission these are unsupported; after admission this
            // same boundary must remain, without broad static/deferred catching.
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_value_boolean_child_paths_match_existing_condition_oracle() {
    let input = Document::from_parsed(
        parse_document(
            "urn:boolean-source",
            b"<r><empty/><zero>0</zero><false>false</false></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("boolean(r/empty)", "true"),
            ("boolean(r/zero)", "true"),
            ("boolean(r/false)", "true"),
            ("boolean(r/missing)", "false"),
            (" boolean( r ) ", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "boolean-value",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    controls("boolean(r/group/a)");
}

#[path = "selected_value_breadth_tests/source_arithmetic_tests.rs"]
mod source_arithmetic;

#[path = "selected_value_breadth_tests/source_id_tests.rs"]
mod source_ids;

#[path = "selected_value_breadth_tests/source_key_tests.rs"]
mod source_keys;

#[path = "selected_value_breadth_tests/format_number_tests.rs"]
mod format_numbers;

#[test]
fn b34_bound_boolean_values_preserve_types_controls_and_scope() {
    let source = Document::from_parsed(
        parse_document("urn:truth", b"<doc/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="text"/>
        <xsl:variable name="empty"/>
        <xsl:variable name="text" select="'false'"/>
        <xsl:template match="doc">
        <xsl:value-of select="boolean($empty)"/>
        <xsl:value-of select="boolean($text)"/>
        <xsl:variable name="local" select="'0'"/>
        <xsl:value-of select="boolean( $local )"/>
        </xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        let run = |control: &mut InvocationControl| execute(&compiled, &source, "truth", control);
        assert!(
            run(&mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::XsltInstruction, 0))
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
            "falsetruetrue"
        );
        for refused in [
            "boolean($local)",
            "boolean($p:text)",
            "boolean($text,$empty)",
            "boolean(string($text))",
            "boolean($text/node())",
        ] {
            let bad = xml.replace("boolean($empty)", refused);
            assert_eq!(
                selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{refused}"
            );
        }
    }
}

#[test]
fn b34_named_child_explicit_position_equality() {
    use source_numbers::input;
    let source = input("<doc><a>A</a><a>B</a><a>C</a></doc>");
    for version in ["1.0", "2.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="text"/>
        <xsl:variable name="first" select="1"/>
        <xsl:template match="doc">
          <xsl:variable name="n">2</xsl:variable>
          <xsl:value-of select="a[position()=$first]"/>
          <xsl:value-of select="a[$n = position()]"/>
          <xsl:value-of select="a[$n]"/>
        </xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        let run =
            |control: &mut InvocationControl| execute(&compiled, &source, "position", control);
        assert!(
            run(&mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::XPathOperation, 0))
            .unwrap_err()
            .contains("FXCT0001")
        );
        let mut limits = WorkLimits::unbounded();
        limits.xpath_operations = 0;
        assert!(
            run(&mut InvocationControl::new(
                CancellationToken::new(),
                limits
            ))
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), "ABA");
        let replace = |expr: &str| {
            selected(&[(PRINCIPAL, &xml.replace("a[position()=$first]", expr))]).unwrap_err()
        };
        assert_eq!(replace("a[position()=$missing]").code, "XPST0008");
        for refused in [
            "a[position()=$p:n]",
            "a[position()!=$n]",
            "a/b[position()=$n]",
            "p:a[position()=$n]",
            "a[position()=$n][1]",
            "a[ $n ]",
            "preceding-sibling::a[position()=$n]",
        ] {
            assert_eq!(
                replace(refused).category,
                FailureCategory::Unsupported,
                "{refused}"
            );
        }
    }
}

#[test]
fn b34_grouped_child_variable_filters_before_suffix() {
    use source_numbers::input;
    let source = input("<doc><p><a/></p><p><a><v>B</v></a><a><v>C</v></a></p></doc>");
    for version in ["1.0", "2.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
          <xsl:output method="text"/>
          <xsl:variable name="second" select="2"/>
          <xsl:param name="first" select="1"/>
          <xsl:template match="doc">
            <xsl:variable name="text" select="'3'"/>
            <xsl:value-of select="(p/a)[$second]/v"/>|<xsl:value-of select="(p/a)[$first]/v"/>|<xsl:value-of select="(p/a)[$text]/v"/>
          </xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        let run = |control: &mut InvocationControl| execute(&compiled, &source, "grouped", control);
        assert!(
            run(&mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::XPathOperation, 0))
            .unwrap_err()
            .contains("FXCT0001")
        );
        let mut limits = WorkLimits::unbounded();
        limits.xpath_operations = 0;
        assert!(
            run(&mut InvocationControl::new(
                CancellationToken::new(),
                limits
            ))
            .unwrap_err()
            .contains("FXCT0002")
        );
        // The first numeric match lacks a suffix. A nonempty string retains all three contexts.
        assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), "B||B");
        let reject = |expr: &str| {
            selected(&[(PRINCIPAL, &xml.replace("(p/a)[$second]/v", expr))]).unwrap_err()
        };
        assert_eq!(reject("(p/a)[$missing]/v").code, "XPST0008");
        for expr in [
            "(p/a)[2]/v",
            "(p/a)[position()=$second]/v",
            "(p/a)[$second]/v/w",
            "(p/*)[$second]/v",
            "(p/a/b)[$second]/v",
            "((p/a))[$second]/v",
            "(p/a)[$p:n]/v",
        ] {
            assert_eq!(
                reject(expr).category,
                FailureCategory::Unsupported,
                "{expr}"
            );
        }
    }
}

#[test]
fn qualified_value_references_use_expanded_lexical_scope() {
    let sheet = |body: &str| {
        format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0" xmlns:p="urn:a" xmlns:q="urn:a" xmlns:b="urn:b">
    <xsl:output method="text"/>
    <xsl:variable name="p:x" select="'global'"/>
    <xsl:variable name="b:x" select="'other'"/>
    <xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
        )
    };
    let xml = sheet(
        r#"<xsl:value-of select="$q:x"/>|<xsl:for-each select="r">
    <xsl:variable name="q:x">local</xsl:variable><xsl:variable name="x" select="'plain'"/>
    <xsl:value-of select="$p:x"/>|<xsl:value-of select="$x"/>|<xsl:value-of xmlns:q="urn:b" select="$q:x"/>
    </xsl:for-each>|<xsl:value-of select="$p:x"/>"#,
    );
    let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
    let input = source_numbers::input("<r/>");
    let expected = "global|local|plain|other|global";
    source_arithmetic::measured_controls(
        &compiled,
        &input,
        expected,
        &[WorkDomain::XsltInstruction, WorkDomain::ResultNode],
    );
    assert!(
        execute(
            &compiled,
            &input,
            "cancel",
            &mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::XsltInstruction, 0)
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
    for expr in ["$p:missing", "$unknown:x", "$p:x/foo", "$p:x:y"] {
        let xml = sheet(&format!(r#"<xsl:value-of select="{expr}"/>"#));
        let error = selected(&[(PRINCIPAL, &xml)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{expr}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    let duplicate =
        sheet(r#"<xsl:variable name="p:v" select="'a'"/><xsl:variable name="q:v" select="'b'"/>"#);
    assert_eq!(
        selected(&[(PRINCIPAL, &duplicate)]).unwrap_err().code,
        "FXST0017"
    );
    for len in [4096, 4097] {
        let local = "v".repeat(len - 3);
        let xml = sheet(&format!(
            r#"<xsl:variable name="p:{local}" select="'a'"/><xsl:value-of select="$q:{local}"/>"#
        ));
        assert_eq!(selected(&[(PRINCIPAL, &xml)]).is_ok(), len == 4096);
    }
    let forward =
        sheet(r#"<xsl:value-of select="$q:x"/>"#).replace("version=\"1.0\"", "version=\"2.0\"");
    assert_eq!(
        selected(&[(PRINCIPAL, &forward)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn selected_parent_attribute_read_uses_immediate_focus() {
    let input = Document::from_parsed(parse_document("urn:parent-attribute",
        br#"<r id="root" xmlns:p="urn:p"><g id="one&amp;two"><n id="self"/><n/></g><g p:id="other"><n/></g><g id="last"><n/></g></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="../@id"/>[<xsl:for-each select="//n"><xsl:value-of select="../@id"/>|</xsl:for-each>]</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        let expected = "[one&two|one&two||last|]";
        let mut measured = InvocationControl::unbounded();
        assert_eq!(
            execute(&compiled, &input, "parent", &mut measured).unwrap(),
            expected
        );
        let visits = measured.consumed(WorkDomain::XPathNodeVisit);
        assert!(visits > 1);
        for budget in [visits - 1, visits] {
            let mut limits = WorkLimits::unbounded();
            limits.xpath_node_visits = budget;
            let result = execute(
                &compiled,
                &input,
                "limit",
                &mut InvocationControl::new(CancellationToken::new(), limits),
            );
            if budget == visits {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 1);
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
        for expression in ["../../@id", "../@p:id", "../@*", "../@id[1]", "../@&#xe9;"] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn direct_local_alias_preserves_scope_and_controls() {
    let sheet = |body: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/>
    <xsl:variable name="global" select="'outside'"/>
    <xsl:template match="r">{body}</xsl:template></xsl:stylesheet>"#
        )
    };
    let input = source_numbers::input("<r id='attr'/>");
    for (declaration, expected) in [
        (r#"<xsl:variable name="a" select="'first'"/>"#, "first"),
        (r#"<xsl:variable name="a" select="@id"/>"#, "attr"),
        (r#"<xsl:variable name="a">temp</xsl:variable>"#, "temp"),
    ] {
        let xml = sheet(&format!(
            r#"{declaration}<xsl:variable name="b" select=" $a "/><xsl:variable name="c" select="$b"/><xsl:value-of select="$c"/>"#
        ));
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        assert_eq!(
            execute(
                &compiler_program(&xml, false),
                &input,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        source_arithmetic::measured_controls(
            &compiled,
            &input,
            expected,
            &[WorkDomain::XPathOperation, WorkDomain::ResultNode],
        );
    }
    for body in [
        r#"<xsl:variable name="b" select="$global"/>"#,
        r#"<xsl:variable name="&#xE9;">t</xsl:variable><xsl:variable name="b" select="$&#xE9;"/>"#,
        r#"<xsl:variable name="a">t</xsl:variable><xsl:variable name="b" select="&#xA0;$a"/>"#,
        r#"<xsl:variable name="b" select="$b"/>"#,
        r#"<xsl:variable name="b" select="$a"/><xsl:variable name="a">later</xsl:variable>"#,
        r#"<xsl:variable name="a">t</xsl:variable><xsl:variable name="b" select="$a/foo"/>"#,
        r#"<xsl:if test="true()"><xsl:variable name="a">inner</xsl:variable></xsl:if><xsl:variable name="b" select="$a"/>"#,
    ] {
        let err = selected(&[(PRINCIPAL, &sheet(body))]).unwrap_err();
        assert_eq!(err.category, FailureCategory::Unsupported, "{body}");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
    let dup =
        sheet(r#"<xsl:variable name="a">t</xsl:variable><xsl:variable name="a" select="$a"/>"#);
    assert_eq!(selected(&[(PRINCIPAL, &dup)]).unwrap_err().code, "FXST0017");
}

#[test]
fn local_first_element_binding_respects_focus_and_cardinality() {
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/>
    <xsl:template match="g"><xsl:variable name="v" select="*[1]"/>[<xsl:value-of select="$v"/>:<xsl:value-of select="$v=2"/>]</xsl:template>
    </xsl:stylesheet>"#;
    let input = source_numbers::input(
        "<r xmlns:p='urn:p'><g>skip<!--skip--><p:x>A</p:x><y>2</y></g><g>empty</g><g><z>2</z><z>D</z></g></r>",
    );
    let program = selected(&[(PRINCIPAL, style)]).unwrap();
    let expected = "[A:false][:false][2:true]";
    assert_eq!(
        execute(
            &compiler_program(style, false),
            &input,
            "ordinary",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
    source_arithmetic::measured_controls(
        &program,
        &input,
        expected,
        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
    );
    for path in ["*[2]", "*[last()]", "x[1]", "descendant::*[1]"] {
        let other = style.replace("*[1]", path);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
}

#[test]
fn local_position_binding_keeps_outer_numeric_focus() {
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/>
    <xsl:template match="doc"><xsl:for-each select="g">
        <xsl:variable name="outer" select="position()"/>
        <xsl:value-of select="$outer='02'"/>[<xsl:for-each select="n">
        <xsl:variable name="inner" select="position()"/>
        <xsl:value-of select="$outer"/>:<xsl:value-of select="$inner"/>;</xsl:for-each>]</xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let input = source_numbers::input("<doc><g><n/><n/></g><g><n/></g><g/></doc>");
    let expected = "false[1:1;1:2;]true[2:1;]false[]";
    for selected_profile in [false, true] {
        source_arithmetic::measured_controls(
            &compiler_program(style, selected_profile),
            &input,
            expected,
            &[
                WorkDomain::XPathOperation,
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultNode,
            ],
        );
    }
    for path in ["position()+1", "last()"] {
        let xml = style.replace("position()", path);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
}

#[test]
fn selected_when_local_integer_equality_uses_shared_boolean_conversion() {
    let input = source_numbers::input("<doc><g><x>2</x><x>1</x></g><g><x>02</x></g><g/></doc>");
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/><xsl:template match="doc"><xsl:for-each select="g">
    <xsl:variable name="v" select="position()"/>
    <xsl:choose><xsl:when test="$v=1">A</xsl:when><xsl:when test="$v=2">B</xsl:when><xsl:otherwise>C</xsl:otherwise></xsl:choose>
    </xsl:for-each></xsl:template></xsl:stylesheet>"#;
    for (binding, expected) in [
        ("position()", "ABC"),
        ("'02'", "BBB"),
        ("contains('ab','a')", "AAA"),
        ("contains('ab','c')", "CCC"),
    ] {
        let xml = style.replace("position()", binding);
        for profile in [false, true] {
            source_arithmetic::measured_controls(
                &compiler_program(&xml, profile),
                &input,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
        }
    }
    for excluded in ["$v=+1", "$v=2147483648", "1=$v", "$v!=1", "$v=1 or $v=2"] {
        let xml = style.replace("$v=1", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}
