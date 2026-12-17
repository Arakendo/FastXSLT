//! Shared numeric string folding repair controls (B13-C01/C02).
use super::*;

#[test]
fn selected_b13_static_atomic_concat() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("concat('a',0002,-0,-0002)", "a20-2"),
            ("concat(false(),'/',true())", "false/true"),
            ("concat(string(9007199254740993),'!')", "9007199254740992!"),
            (
                "concat('雪😀',string('0002'),string(false()))",
                "雪😀0002false",
            ),
            ("concat(string(''),string(-0))", "0"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "atomic-concat",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "concat('x',1.5)",
            "concat('x',+1)",
            "concat('x',1e0)",
            // Source + i32 concatenation is covered by B25-S26.
            "concat(r,true())",
            "concat(r,string(1))",
            "concat('x',string(string(1)))",
            "concat('x',number('1'))",
            "concat('x',concat('y','z'))",
            "concat('x',fn:true())",
            "fn:concat('x',1)",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    controls("concat('雪😀',string(9007199254740993))");
}

#[test]
fn b13_c02_source_concat_numeric_preflight() {
    let mut actual = Vec::new();
    for operand in ["'one'", "r/group/a"] {
        for literal in ["-0", "0002", "9007199254740993"] {
            let expression = format!("concat({operand},{literal})");
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            );
            let document = Document::from_parsed(
                parse_document(
                    "urn:b13-c02",
                    xml.as_bytes(),
                    super::super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            let output = execute(
                &compile_stylesheet(&document).unwrap(),
                &source(),
                "source-concat-preflight",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            eprintln!("B13-C02\t{expression}\t{output}");
            actual.push(output);
        }
    }
    assert_eq!(
        actual,
        [
            "one0",
            "one2",
            "one9007199254740992",
            "one0",
            "one2",
            "one9007199254740992"
        ]
    );
}

#[test]
fn b13_c02_numeric_parts_preserve_limits_and_reuse() {
    for (literal, expected) in [
        ("-0002", "one-2"),
        ("+2", "one2"),
        ("9007199254740991", "one9007199254740991"),
        ("9223372036854775807", "one9223372036854776000"),
        ("-9223372036854775808", "one-9223372036854776000"),
        ("'-0'", "one-0"),
        ("'0002'", "one0002"),
    ] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="concat(r/group/a,{literal})"/></xsl:template></xsl:stylesheet>"#
        );
        let document = Document::from_parsed(
            parse_document(
                "urn:b13-c02-control",
                xml.as_bytes(),
                super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        let compiled = compile_stylesheet(&document).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &source(),
                "concat",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        for domain in [
            WorkDomain::XPathNodeVisit,
            WorkDomain::XdmStringValueNode,
            WorkDomain::XsltInstruction,
        ] {
            assert!(
                execute(
                    &compiled,
                    &source(),
                    "concat-cancel",
                    &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
        }
        let mut limits = WorkLimits::unbounded();
        limits.result_nodes = 0;
        assert!(
            execute(
                &compiled,
                &source(),
                "concat-budget",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert_eq!(
            execute(
                &compiled,
                &source(),
                "concat-reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn selected_b13_atomic_string_conversion() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("string(-0)", "0"),
            ("string(0002)", "2"),
            ("string(-0002)", "-2"),
            ("string(9007199254740993)", "9007199254740992"),
            ("string('0002')", "0002"),
            ("string('')", ""),
            ("string('雪😀')", "雪😀"),
            ("string(true())", "true"),
            ("string(false())", "false"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "atomic-string",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "string(1.0)",
            "string(+1)",
            "string(1e0)",
            "string(1+1)",
            "string(number('1'))",
            "string(string(1))",
            "string(not(false()))",
            "string(fn:true())",
            "string($v)",
            "fn:string(1)",
            "string(1,2)",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
    controls("string(9007199254740993)");
    controls("string('雪😀')");
}

#[test]
fn b13_c01_all_static_string_consumers_and_controls() {
    for version in ["1.0", "3.0"] {
        let large = if version == "1.0" {
            "9007199254740992"
        } else {
            "9007199254740993"
        };
        for (argument, expected) in [
            ("-0", "0"),
            ("0002", "2"),
            ("-0002", "-2"),
            ("9007199254740993", large),
            ("'0002'", "0002"),
            ("'-0'", "-0"),
            ("true()", "true"),
            ("false()", "false"),
        ] {
            let direct = format!("string({argument})");
            let concat = format!("concat('', string(string({argument})))");
            for (global, body) in [
                (
                    String::new(),
                    format!(r#"<xsl:value-of select="{concat}"/>"#),
                ),
                (
                    format!(r#"<xsl:variable name="v" select="{direct}"/>"#),
                    r#"<xsl:value-of select="$v"/>"#.to_owned(),
                ),
                (
                    String::new(),
                    format!(
                        r#"<xsl:variable name="v"><xsl:value-of select="{concat}"/></xsl:variable><xsl:value-of select="$v"/>"#
                    ),
                ),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/>{global}<xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
                );
                let document = Document::from_parsed(
                    parse_document(
                        "urn:b13-c01-consumers",
                        xml.as_bytes(),
                        super::super::super::super::XML_LIMITS,
                    )
                    .unwrap(),
                )
                .unwrap();
                let compiled = compile_stylesheet(&document).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &source(),
                        "fold-consumer",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected,
                    "{version}: {xml}"
                );
                assert!(
                    execute(
                        &compiled,
                        &source(),
                        "fold-cancel",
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
                        "fold-budget",
                        &mut InvocationControl::new(CancellationToken::new(), limits)
                    )
                    .unwrap_err()
                    .contains("FXCT0002")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source(),
                        "fold-reuse",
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
fn b13_c01_large_integer_and_literal_folding_boundaries() {
    use crate::xpath::static_string_experiment::{
        fold_concat_with_compatibility, fold_string_with_compatibility,
    };
    let huge = "9".repeat(400);
    for (lexical, legacy, modern) in [
        (huge.clone(), "Infinity".to_owned(), huge.clone()),
        (
            format!("-{huge}"),
            "-Infinity".to_owned(),
            format!("-{huge}"),
        ),
        (
            "0000000000000000000000000000000000000000000000000".to_owned(),
            "0".to_owned(),
            "0".to_owned(),
        ),
    ] {
        for (compatibility, expected) in [(true, legacy), (false, modern)] {
            assert_eq!(
                fold_string_with_compatibility(&format!("string({lexical})"), compatibility),
                Some(expected.clone())
            );
            assert_eq!(
                fold_concat_with_compatibility(&format!("concat('',{lexical})"), compatibility),
                Some(expected)
            );
        }
    }
    for expression in ["string(1.0)", "string(+1)", "string(1e0)", "string(path)"] {
        for compatibility in [true, false] {
            assert_eq!(
                fold_string_with_compatibility(expression, compatibility),
                None
            );
        }
    }
}

#[test]
fn b13_c01_numeric_string_conversion_preflight() {
    let mut actual = Vec::new();
    for version in ["1.0", "3.0"] {
        for expression in ["string(-0)", "string(0002)", "string(9007199254740993)"] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            );
            let document = Document::from_parsed(
                parse_document(
                    "urn:b13-c01",
                    xml.as_bytes(),
                    super::super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            let output = execute(
                &compile_stylesheet(&document).unwrap(),
                &source(),
                "numeric-string-preflight",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            eprintln!("B13-C01\t{version}\t{expression}\t{output}");
            actual.push(output);
        }
    }
    assert_eq!(
        actual,
        ["0", "2", "9007199254740992", "0", "2", "9007199254740993"]
    );
}

#[test]
fn consolidation_c2_finite_literal_values_and_controls() {
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("0", "0"),
            ("-0.0", "0"),
            ("0002.5000", "2.5"),
            (".5", "0.5"),
            ("-.5", "-0.5"),
            ("  2.5  ", "2.5"),
            ("9007199254740993", "9007199254740992"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "c2-literal",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    controls("9007199254740993");
    controls("-.5");
}

#[test]
fn context_nan_conversion_preserves_non_xml_spaces() {
    for expression in [
        "contains(number(.),'NaN')",
        "string(number(.))='NaN'",
        "'NaN' = string(number(.))",
    ] {
        let style = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="r"><xsl:choose><xsl:when test="{expression}">N</xsl:when><xsl:otherwise>Y</xsl:otherwise></xsl:choose>|<xsl:if test="{expression}">bad</xsl:if></xsl:template>
        </xsl:stylesheet>"#
        );
        for selected_profile in [false, true] {
            let program = compiler_program(&style, selected_profile);
            for (value, expected) in [
                ("&#xA0;42&#xA0;", "N|bad"),
                ("&#x2003;42", "N|bad"),
                (" &#x9;-4<b>2</b>.5&#xA;&#xD;", "Y|"),
                (".5", "Y|"),
                ("+1", "N|bad"),
                ("1e2", "N|bad"),
                ("", "N|bad"),
                ("42.", "Y|"),
            ] {
                let source = source_numbers::input(&format!("<r>{value}</r>"));
                source_arithmetic::measured_controls(
                    &program,
                    &source,
                    expected,
                    &[
                        WorkDomain::XPathOperation,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ],
                );
            }
        }

        let forward = style.replace("version=\"1.0\"", "version=\"2.0\"");
        assert_eq!(
            selected(&[(PRINCIPAL, &forward)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
        for excluded in [
            "contains(number(a),'NaN')",
            "contains(number(.),'nan')",
            "string(number(.))='0'",
            "not(contains(number(.),'NaN'))",
        ] {
            let other = style.replace(expression, excluded);
            assert_eq!(
                selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}
