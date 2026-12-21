//! Bounded selected default-format literal calls through the shared formatter.
use super::*;

#[test]
fn selected_b27_literal_default_format_number() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
            )
        };
        let value = |expression: &str| format!(r#"<xsl:value-of select="{expression}"/>"#);
        for (expression, expected) in [
            ("format-number(1, '#,##0')", "1"),
            ("format-number(12345, '#,##0')", "12,345"),
            ("format-number(-12345, '#,##0')", "-12,345"),
            ("format-number(1, '000')", "001"),
            ("format-number(0, '0.00')", "0.00"),
            ("format-number(12, '0.00')", "12.00"),
            ("format-number(1000, '###0')", "1000"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &sheet(&value(expression)))]).unwrap();
            source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        let invalid = value("format-number(1, '0.0.0')");
        let compiled = selected(&[(PRINCIPAL, &sheet(&invalid))]).unwrap();
        let error = execute(
            &compiled,
            &source,
            "invalid-picture",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(error.contains("XTDE1310"), "{error}");
        let skipped = sheet(&format!(
            r#"<xsl:if test="false()">{invalid}</xsl:if><xsl:text>done</xsl:text>"#
        ));
        let compiled = selected(&[(PRINCIPAL, &skipped)]).unwrap();
        source_arithmetic::measured_controls(&compiled, &source, "done", &[WorkDomain::ResultNode]);
        for expression in [
            "format-number(+1,'0')",
            "format-number(2147483648,'0')",
            "format-number(a,'0')",
            "format-number(1,@p)",
            "format-number(1,'0','named')",
            "format-number(1,'')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(&value(expression)))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
        let expression = format!("format-number(1,'{}')", "0".repeat(129));
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(&value(&expression)))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn b27_c01_format_number_string_conversion_preflight() {
    let source = source_numbers::input("<r/>");
    let mut mismatches = Vec::new();
    for (operand, expected) in [
        ("'+1'", "NaN"),
        ("'&#xA0;1&#xA0;'", "NaN"),
        ("'1e2'", "NaN"),
        ("'Infinity'", "NaN"),
        ("' 1 '", "1"),
        ("'foo'", "NaN"),
    ] {
        let style = source_numbers::input(&format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="format-number({operand},'0')"/></xsl:template></xsl:stylesheet>"#
        ));
        let compiled = compile_stylesheet(&style).unwrap();
        let actual = execute(
            &compiled,
            &source,
            "format-string-preflight",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        source_arithmetic::measured_controls(
            &compiled,
            &source,
            expected,
            &[WorkDomain::ResultNode],
        );
        println!("{operand}: expected={expected}, actual={actual}");
        if actual != expected {
            mismatches.push(format!("{operand}: {actual} != {expected}"));
        }
    }
    assert!(mismatches.is_empty(), "{}", mismatches.join("; "));
}

#[test]
fn selected_b27_quoted_default_format_number() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (operand, expected) in [
            ("'foo'", "NaN"),
            ("'+1'", "NaN"),
            ("'1e2'", "NaN"),
            ("'Infinity'", "NaN"),
            ("'&#xA0;1&#xA0;'", "NaN"),
            ("' 1 '", "1"),
            ("'-12'", "-12"),
            ("''", "NaN"),
            ("&quot;2&quot;", "2"),
        ] {
            let compiled =
                selected(&[(PRINCIPAL, &sheet(&format!("format-number({operand},'0')")))]).unwrap();
            source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        let invalid = selected(&[(PRINCIPAL, &sheet("format-number('foo','0.0.0')"))]).unwrap();
        let error = execute(
            &invalid,
            &source,
            "quoted-invalid-picture",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(error.contains("XTDE1310"), "{error}");
        for expression in [
            "format-number(number('1'),'0')",
            "format-number('1,2','0')",
            "format-number('1','0','named')",
            "format-number('1',@p)",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
        let expression = format!("format-number('{}','0')", "1".repeat(129));
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(&expression))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_b27_decimal_default_format_number() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (expression, expected) in [
            ("format-number(239236.588,'00000.00')", "239236.59"),
            ("format-number(-239236.588,'00000.00')", "-239236.59"),
            ("format-number(.25,'0.00')", "0.25"),
            ("format-number(-.25,'0.00')", "-0.25"),
            ("format-number(1.,'0.00')", "1.00"),
            ("format-number(-0.0,'0.00')", "0.00"),
            ("format-number(1.5,'0')", "2"),
            ("format-number(12.5,'#,##0.000')", "12.500"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &sheet(expression))]).unwrap();
            source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        for expression in [
            "format-number(1e2,'0')",
            "format-number(+1.5,'0')",
            "format-number(2147483648,'0')",
            "format-number(1.5,'0','f')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
        let expression = format!("format-number(0.{},'0')", "1".repeat(31));
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(&expression))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_b27_product_default_format_number() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (expression, expected) in [
            ("format-number(1.25*2,'000.00')", "002.50"),
            ("format-number(-1.25*2,'0.00')", "-2.50"),
            ("format-number(-0 * 2,'0.00')", "0.00"),
            ("format-number(1000*2,'#,##0.00')", "2,000.00"),
            ("format-number(.25*1.,'0.00')", "0.25"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &sheet(expression))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source,
                    "product-preflight",
                    &mut InvocationControl::unbounded()
                )
                .as_deref(),
                Ok(expected),
                "{expression}"
            );
            source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        for expression in [
            "format-number(1.25 * -2,'0.00')",
            "format-number(1.25*-2,'0.00')",
            "format-number(-1.25 * -2,'0.00')",
            "format-number(1*2*3,'0')",
            "format-number(1*2+3,'0')",
            "format-number('1'*2,'0')",
            "format-number(v*2,'0')",
            "format-number(1e2*2,'0')",
            "format-number(1*2,'0','f')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b27_division_default_format_number() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (expression, expected) in [
            ("format-number(1 div 0,'0.00')", "Infinity"),
            ("format-number(-1 div 0,'0.00')", "-Infinity"),
            ("format-number(0 div 0,'0.00')", "NaN"),
            ("format-number(1 div 2,'000.00')", "000.50"),
            ("format-number(-1 div 2,'0.00')", "-0.50"),
            ("format-number(0 div 2,'0.00')", "0.00"),
            ("format-number(1 div 3,'0.00')", "0.33"),
            ("format-number(2000 div 2,'#,##0')", "1,000"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &sheet(expression))]).unwrap();
            source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        let compiled = selected(&[(PRINCIPAL, &sheet("format-number(0 div 0,'0.0.0')"))]).unwrap();
        let error = execute(
            &compiled,
            &source,
            "nan-picture",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(error.contains("XTDE1310"), "{error}");
        for expression in [
            "format-number(1 div -2,'0')",
            "format-number(1 div +2,'0')",
            "format-number(1.5 div 2,'0')",
            "format-number('1' div 2,'0')",
            "format-number(1 div 2 div 3,'0')",
            "format-number(1*2 div 3,'0')",
            "format-number(1 div (2),'0')",
            "format-number(v div 2,'0')",
            "format-number(1 div 2,'0','f')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b27_grouped_product_default_format_number() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (expression, expected) in [
            ("format-number(1.25*(-2),'0.00')", "-2.50"),
            ("format-number(-1.25 * (-2),'0.00')", "2.50"),
            ("format-number(1.25 * ( 2 ),'0.00')", "2.50"),
            ("format-number(0 * (-2),'0.00')", "0.00"),
            ("format-number(1000 * (2),'#,##0')", "2,000"),
            ("format-number(1*(2),'000')", "002"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &sheet(expression))]).unwrap();
            source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        for expression in [
            "format-number(1*(-(2)),'0')",
            "format-number(1*((2)),'0')",
            "format-number((1)*2,'0')",
            "format-number((1*2),'0')",
            "format-number(1*(2+3),'0')",
            "format-number(1*('2'),'0')",
            "format-number(1*(v),'0')",
            "format-number(1 div (2),'0')",
            "format-number(1 * -2,'0')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b27_scaled_default_format_number() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (expression, expected) in [
            ("format-number(0.4857,'###.###%')", "48.57%"),
            ("format-number(0.4857,'###.###&#8240;')", "485.7\u{2030}"),
            ("format-number(0.25,'00%')", "25%"),
            ("format-number(-.25,'0.0%')", "-25.0%"),
            ("format-number(0,'000%')", "000%"),
            ("format-number(12,'#,##0%')", "1,200%"),
            ("format-number('foo','0%')", "NaN"),
            ("format-number(1 div 0,'0%')", "Infinity%"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &sheet(expression))]).unwrap();
            source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        let invalid = selected(&[(PRINCIPAL, &sheet("format-number(1,'0.0.0%')"))]).unwrap();
        let error = execute(
            &invalid,
            &source,
            "scaled-picture",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(error.contains("XTDE1310"), "{error}");
        for expression in [
            "format-number(1,'%0')",
            "format-number(1,'0%%')",
            "format-number(1,'0%&#8240;')",
            "format-number(1,'%')",
            "format-number(1,'USD0%')",
            "format-number(1,'0%;0%')",
            "format-number(1,'0%','named')",
            "format-number(1,'0%foo')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b27_affixed_default_format_number() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (expression, expected) in [
            ("format-number(1.25,'PRE000.00POST')", "PRE001.25POST"),
            ("format-number(-1.25,'PRE0.00POST')", "-PRE1.25POST"),
            ("format-number(0,'PRE0POST')", "PRE0POST"),
            ("format-number(2000,'PRE#,##0')", "PRE2,000"),
            ("format-number(2,'0POST')", "2POST"),
            ("format-number('foo','PRE0POST')", "NaN"),
            ("format-number(1 div 0,'PRE0POST')", "PREInfinityPOST"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &sheet(expression))]).unwrap();
            source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        let invalid = selected(&[(PRINCIPAL, &sheet("format-number(1,'PRE0.0.0POST')"))]).unwrap();
        let error = execute(
            &invalid,
            &source,
            "affix-picture",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(error.contains("XTDE1310"), "{error}");
        for expression in [
            "format-number(1,'PRE')",
            "format-number(1,'0PRE0')",
            "format-number(1,'PRE0%')",
            "format-number(1,'PRE0;POST0')",
            "format-number(1,'PRE-0')",
            "format-number(1,'PRE 0 0')",
            "format-number(1,'&#164;0')",
            "format-number(1,'PRE0','named')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
        let long = format!("format-number(1,'{}0')", "P".repeat(128));
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(&long))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_b27_subpicture_default_format_number() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (expression, expected) in [
            ("format-number(-12.5,'000.00;(0)')", "(012.50)"),
            ("format-number(12.5,'+0.00;-0')", "+12.50"),
            ("format-number(-12.5,'+0.00;-0')", "-12.50"),
            ("format-number(-0.0,'+0.00;(0)')", "+0.00"),
            ("format-number(-2,'0;0')", "-2"),
            ("format-number('foo','+0;(0)')", "NaN"),
            ("format-number(-1 div 0,'0;(0)')", "(Infinity)"),
            ("format-number(-2000,'#,##0;(0)')", "(2,000)"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &sheet(expression))]).unwrap();
            source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        let invalid = selected(&[(PRINCIPAL, &sheet("format-number(1,'0.0.0;(0)')"))]).unwrap();
        let error = execute(
            &invalid,
            &source,
            "subpicture",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(error.contains("XTDE1310"), "{error}");
        for expression in [
            "format-number(1,'0;0;0')",
            "format-number(1,';0')",
            "format-number(1,'0;')",
            "format-number(1,'PRE0;POST0')",
            "format-number(1,'0%;(0%)')",
            "format-number(1,'0;((0))')",
            "format-number(1,'0;-(0)')",
            "format-number(1,'0;(+0)')",
            "format-number(1,'0;(0)','named')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b31_space_format_affixes() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (expression, expected) in [
            ("format-number(-1234.5,'###0.00 ')", "-1234.50 "),
            ("format-number(1.25,' PRE0.00 POST ')", " PRE1.25 POST "),
            ("format-number(-1.25,' PRE0.00 POST ')", "- PRE1.25 POST "),
            ("format-number(0,' 0 ')", " 0 "),
            ("format-number('foo',' PRE0 POST ')", "NaN"),
            ("format-number(1 div 0,' PRE0 POST ')", " PREInfinity POST "),
        ] {
            let program = selected(&[(PRINCIPAL, &sheet(expression))]).unwrap();
            source_arithmetic::measured_controls(
                &program,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        let bad = selected(&[(PRINCIPAL, &sheet("format-number(1,' 0.0.0 ')"))]).unwrap();
        assert!(
            execute(
                &bad,
                &source,
                "invalid",
                &mut InvocationControl::unbounded()
            )
            .unwrap_err()
            .contains("XTDE1310")
        );
        for expression in [
            "format-number(1,'0 0')",
            "format-number(1,'&#164;0')",
            "format-number(1,' 0 ','named')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b31_number_of_formatted_literal() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (inner, expected) in [
            ("format-number(-1234.5,'###0.00 ')", "-1234.5"),
            ("format-number(0,' 0.00 ')", "0"),
            ("format-number(12,'0000')", "12"),
            ("format-number(1234,'#,##0')", "NaN"),
            ("format-number(1,'PRE0')", "NaN"),
            ("format-number('foo','0')", "NaN"),
            ("format-number(1 div 0,'0')", "NaN"),
        ] {
            let program = selected(&[(PRINCIPAL, &sheet(&format!("number({inner})")))]).unwrap();
            source_arithmetic::measured_controls(
                &program,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        for expression in [
            "number(number(format-number(1,'0')))",
            "number(format-number(child,'0'))",
            "number(format-number(1,'0','named'))",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b31_rounded_format_literal() {
    let source = source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expression: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            )
        };
        for (number, expected) in [
            ("-.5", "0.00"),
            ("-0.0", "0.00"),
            ("0.0", "0.00"),
            ("1.5", "2.00"),
            ("-1.5", "-1.00"),
            ("-1.6", "-2.00"),
            ("1234.5", "1,235.00"),
        ] {
            let expression = format!("format-number(round({number}),'#,##0.00')");
            let program = selected(&[(PRINCIPAL, &sheet(&expression))]).unwrap();
            source_arithmetic::measured_controls(
                &program,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        for expression in [
            "format-number(round(round(1)),'0')",
            "format-number(round(child),'0')",
            "format-number(round(1+2),'0')",
            "format-number(floor(1.5),'0')",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

fn special_decimal_sheet(declaration: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">{declaration}
    <xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="format-number(1 div 0,'0')"/>|<xsl:value-of select="format-number(-1 div 0,'0')"/>|<xsl:value-of select="format-number('foo','0')"/>|<xsl:value-of select="format-number(2,'000')"/></xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn selected_special_decimal_symbols_are_program_local_and_charged() {
    let source = source_numbers::input("<r/>");
    for (declaration, expected) in [
        (
            "<xsl:decimal-format infinity='無限'/>",
            "無限|-無限|NaN|002",
        ),
        (
            "<xsl:decimal-format NaN='非数'/>",
            "Infinity|-Infinity|非数|002",
        ),
        (
            "<xsl:decimal-format minus-sign='−'/>",
            "Infinity|−Infinity|NaN|002",
        ),
        ("", "Infinity|-Infinity|NaN|002"),
    ] {
        let style = special_decimal_sheet(declaration);
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        let ordinary = compiler_program(&style, false);
        assert_eq!(
            execute(
                &ordinary,
                &source,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        source_arithmetic::measured_controls(
            &program,
            &source,
            expected,
            &[WorkDomain::ResultNode],
        );
        for result_text_bytes in [0, expected.len() - 1, expected.len()] {
            let mut control = InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    result_text_bytes,
                    ..WorkLimits::unbounded()
                },
            );
            let result = execute(&program, &source, "bytes", &mut control);
            if result_text_bytes == expected.len() {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
    }
}

#[test]
fn selected_special_decimal_symbols_exclude_graphs_and_other_properties() {
    let declaration = "<xsl:decimal-format NaN='none'/>";
    let bounded =
        |n| special_decimal_sheet(&format!("<xsl:decimal-format NaN='{}'/>", "é".repeat(n)));
    selected(&[(PRINCIPAL, &bounded(2048))]).unwrap();
    for sheet in [
        bounded(2049),
        special_decimal_sheet(&declaration.repeat(2)),
        special_decimal_sheet("<xsl:decimal-format name='n' infinity='big'/>"),
        special_decimal_sheet("<xsl:decimal-format NaN='none' infinity='big'/>"),
        special_decimal_sheet("<xsl:decimal-format percent='pp'/>"),
        special_decimal_sheet("<xsl:decimal-format per-mille='7'/>"),
        special_decimal_sheet("<xsl:decimal-format per-mille='m' percent='p'/>"),
        special_decimal_sheet("<xsl:decimal-format NaN='x'>content</xsl:decimal-format>"),
        special_decimal_sheet(declaration).replace("version=\"1.0\"", "version=\"2.0\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    let dep = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"/>"#;
    let principal = special_decimal_sheet(&format!("<xsl:include href='dep.xsl'/>{declaration}"));
    assert_eq!(
        selected(&[
            (PRINCIPAL, &principal),
            ("https://example.invalid/dep.xsl", dep)
        ])
        .unwrap_err()
        .category,
        FailureCategory::Unsupported
    );
}

#[test]
fn selected_decimal_minus_sign_applies_only_to_implicit_signs() {
    let source = source_numbers::input("<r/>");
    for (declaration, sign) in [
        ("<xsl:decimal-format minus-sign='_'/>", "_"),
        ("<xsl:decimal-format minus-sign='−'/>", "−"),
        ("", "-"),
    ] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">{declaration}
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:value-of select="format-number(-1234.5,'#,##0.0')"/>|<xsl:value-of select="format-number(-2,'0;0')"/>|<xsl:value-of select="format-number(-2,'+0;-0')"/>|<xsl:value-of select="format-number(2,'0')"/>
        </xsl:template></xsl:stylesheet>"#
        );
        let expected = format!("{sign}1,234.5|{sign}2|-2|2");
        let ordinary = compiler_program(&style, false);
        assert_eq!(
            execute(
                &ordinary,
                &source,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        source_arithmetic::measured_controls(
            &program,
            &source,
            &expected,
            &[WorkDomain::ResultNode],
        );
    }
    for sign in ["", "--", "7", "a", " ", "%", "#", ".", ",", ";", "‰"] {
        let sheet = special_decimal_sheet(&format!("<xsl:decimal-format minus-sign='{sign}'/>"));
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{sign}"
        );
    }
}

fn decimal_call_sheet(declaration: &str, expression: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">{declaration}
    <xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
    )
}

fn check_decimal_call(style: &str, expected: &str) {
    let source = source_numbers::input("<r/>");
    let ordinary = compiler_program(style, false);
    assert_eq!(
        execute(
            &ordinary,
            &source,
            "ordinary",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
    let program = selected(&[(PRINCIPAL, style)]).unwrap();
    source_arithmetic::measured_controls(&program, &source, expected, &[WorkDomain::ResultNode]);
    for result_text_bytes in [0, expected.len() - 1, expected.len()] {
        let mut control = InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                result_text_bytes,
                ..WorkLimits::unbounded()
            },
        );
        let result = execute(&program, &source, "bytes", &mut control);
        if result_text_bytes == expected.len() {
            assert_eq!(result.unwrap(), expected);
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
    }
}

#[test]
fn selected_custom_scale_markers_are_program_local() {
    for (declaration, picture, expected) in [
        ("<xsl:decimal-format percent='c'/>", "###.###c", "48.57c"),
        ("<xsl:decimal-format per-mille='m'/>", "###.###m", "485.7m"),
        ("<xsl:decimal-format per-mille='c'/>", "c0.0", "c485.7"),
        ("<xsl:decimal-format percent='P'/>", "P0.00", "P48.57"),
        ("", "0.000c", "0.486c"),
    ] {
        let sheet = decimal_call_sheet(declaration, &format!("format-number(0.4857,'{picture}')"));
        check_decimal_call(&sheet, expected);
    }
}

#[test]
fn repeated_scale_markers_fail_only_when_evaluated() {
    let source = source_numbers::input("<r/>");
    for property in ["percent", "per-mille"] {
        let style = decimal_call_sheet(
            &format!("<xsl:decimal-format {property}='c'/>"),
            "format-number(2,'c0c')",
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        assert!(
            execute(
                &program,
                &source,
                "invalid",
                &mut InvocationControl::unbounded()
            )
            .unwrap_err()
            .contains("XTDE1310")
        );
        let skipped = style
            .replace("<xsl:value-of", r#"<xsl:if test="false()"><xsl:value-of"#)
            .replace("</xsl:template>", "</xsl:if>ok</xsl:template>");
        check_decimal_call(&skipped, "ok");
    }
}

#[test]
fn selected_negative_picture_prefix_is_literal_and_does_not_double_the_sign() {
    for (sign, value, picture, expected) in [
        ("_", "-1234.5", "+#,##0.0;_0", "_1,234.5"),
        ("−", "-2", "00;_0", "_02"),
        ("_", "-2", "0;!0", "!2"),
        ("_", "2", "+0;_0", "+2"),
        ("_", "0", "+0;_0", "+0"),
        ("−", "-2", "0", "−2"),
    ] {
        let sheet = decimal_call_sheet(
            &format!("<xsl:decimal-format minus-sign='{sign}'/>"),
            &format!("format-number({value},'{picture}')"),
        );
        check_decimal_call(&sheet, expected);
    }
    for picture in [
        "_0;0", "0;__0", "0;_+0", "0;_(0)", "0;0_", "0;_0%", "0;%0", "0;_0;0", "0;_", "0;x0",
    ] {
        let sheet = decimal_call_sheet("", &format!("format-number(-2,'{picture}')"));
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().code,
            "FXAR0031",
            "{picture}"
        );
    }
}

#[test]
fn selected_custom_digit_pictures_are_declaration_local() {
    let marks = "<xsl:decimal-format digit='!' pattern-separator=':'/>";
    for (expr, expected) in [
        ("format-number(1234.5,'+!,!!!.!:-!,!!!.!')", "+1,234.5"),
        ("format-number(-1234.5,'+!,!!!.!:-!,!!!.!')", "-1,234.5"),
        ("format-number(-1234.5,'!,!!!.!')", "-1,234.5"),
    ] {
        check_decimal_call(&decimal_call_sheet(marks, expr), expected);
        assert_eq!(
            selected(&[(PRINCIPAL, &decimal_call_sheet("", expr))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported
        );
    }
    let other = "<xsl:decimal-format digit='?' pattern-separator='|'/>";
    check_decimal_call(
        &decimal_call_sheet(other, "format-number(12,'??|??')"),
        "12",
    );
    for (decl, expr) in [
        (marks, "format-number(@n,'!!')"),
        (marks, "format-number(12,'!!:!!:!!')"),
        (marks, "format-number(12,'!!','fmt')"),
        (other, "format-number(12,'!!')"),
        (
            "<xsl:decimal-format digit='!' pattern-separator='!'/>",
            "format-number(1,'0')",
        ),
        (
            "<xsl:decimal-format digit='!' pattern-separator='%'/>",
            "format-number(1,'0')",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &decimal_call_sheet(decl, expr))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{expr}"
        );
    }
    for width in [128, 129] {
        let sheet = decimal_call_sheet(marks, &format!("format-number(1,'{}')", "!".repeat(width)));
        assert_eq!(selected(&[(PRINCIPAL, &sheet)]).is_ok(), width == 128);
    }
}

#[test]
fn selected_custom_picture_errors_are_dynamic() {
    for sheet in [
        decimal_call_sheet(
            "<xsl:decimal-format digit='!' pattern-separator=':'/>",
            "format-number(12,'!.!.!')",
        ),
        decimal_call_sheet(
            "<xsl:decimal-format decimal-separator='|' grouping-separator=' '/>",
            "format-number(12,'0|0|0')",
        ),
    ] {
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let source = source_numbers::input("<r/>");
        let err = execute(
            &compiled,
            &source,
            "bad",
            &mut InvocationControl::unbounded(),
        )
        .unwrap_err();
        assert!(err.contains("XTDE1310"), "{err}");
        let skipped = sheet
            .replace("<xsl:value-of", r#"<xsl:if test="false()"><xsl:value-of"#)
            .replace("</xsl:template>", "</xsl:if>ok</xsl:template>");
        check_decimal_call(&skipped, "ok");
    }
}

#[test]
fn selected_custom_separators_preserve_grouping_spaces_and_declaration_errors() {
    let pair = |decimal: &str, grouping: &str| {
        format!(
            "<xsl:decimal-format decimal-separator='{decimal}' grouping-separator='{grouping}'/>"
        )
    };
    for (decimal, grouping, picture, expected) in [
        ("|", ".", "0.000|00", "1.234|50"),
        (",", " ", "# ###,##", "1 234,5"),
        (",", ".", "#.###,##", "1.234,5"),
    ] {
        check_decimal_call(
            &decimal_call_sheet(
                &pair(decimal, grouping),
                &format!("format-number(1234.5,'{picture}')"),
            ),
            expected,
        );
    }
    let dup = decimal_call_sheet(&pair("!", "!"), "format-number(12,'##!##')");
    let error = selected(&[(PRINCIPAL, &dup)]).unwrap_err();
    assert_eq!(error.code, "XTSE0020");
    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    for (decimal, grouping) in [(" ", ","), ("|", "  "), ("||", ","), ("#", "."), (",", "%")] {
        let xml = decimal_call_sheet(&pair(decimal, grouping), "format-number(12,'0')");
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn nested_decimal_format_reaches_message_and_local_tree_value() {
    let source = source_numbers::input("<r/>");
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:decimal-format minus-sign="_"/><xsl:output method="text"/>
    <xsl:template match="/">
        <xsl:variable name="v"><xsl:value-of select="format-number(-2,'0')"/></xsl:variable>
        <xsl:message><xsl:value-of select="format-number(-3,'0')"/></xsl:message>
        <xsl:value-of select="$v"/>
    </xsl:template></xsl:stylesheet>"#;
    for selected_profile in [false, true] {
        let program = compiler_program(style, selected_profile);
        let mut control = InvocationControl::unbounded();
        let result = execute(&program, &source, "nested", &mut control).unwrap();
        assert_eq!(
            (
                result.as_str(),
                control.messages().first().map(String::as_str)
            ),
            ("_2", Some("_3"))
        );
        source_arithmetic::measured_controls(
            &program,
            &source,
            "_2",
            &[WorkDomain::ResultNode, WorkDomain::ResultTextByte],
        );
    }
}

#[test]
fn selected_named_minus_sign_is_local_to_the_requested_format() {
    for sign in ["_", "−"] {
        let declaration = format!("<xsl:decimal-format name='custom' minus-sign='{sign}'/>");
        let style = decimal_call_sheet(&declaration, "format-number(-1234.5,'#,##0.0','custom')");
        let pair = style.replace(
            "</xsl:template>",
            r#"|<xsl:value-of select="format-number(-1234.5,'#,##0.0')"/></xsl:template>"#,
        );
        let expected = format!("{sign}1,234.5|-1,234.5");
        check_decimal_call(&pair, &expected);
        check_decimal_call(
            &pair.replace(&declaration, "").replace(
                "</xsl:stylesheet>",
                &format!("{declaration}</xsl:stylesheet>"),
            ),
            &expected,
        );
        check_decimal_call(&style.replace("-1234.5", "1234.5"), "1,234.5");
    }
}

#[test]
fn selected_named_minus_sign_keeps_graph_and_literal_guards() {
    let decl = "<xsl:decimal-format name='n' minus-sign='_'/>";
    let sheet = decimal_call_sheet(decl, "format-number(-1,'0','n')");
    let dep = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"/>"#;
    for other in [
        sheet.replace("'0','n'", "'0','wrong'"),
        sheet.replace("'0','n'", "'0',name()"),
        sheet.replace("'0','n'", "'0%','n'"),
        sheet.replace("'n'", "'xsl:n'"),
        sheet.replace("'n'", "'é'"),
        sheet.replace(decl, &decl.repeat(2)),
        sheet.replace("minus-sign", "percent"),
        sheet.replace("minus-sign=", "digit='!' minus-sign="),
        sheet.replace(decl, &format!("<xsl:include href='dep.xsl'/>{decl}")),
        sheet.replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[
                (PRINCIPAL, &other),
                ("https://example.invalid/dep.xsl", dep)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn selected_named_format_reaches_tree_values_and_messages() {
    let source = source_numbers::input("<r/>");
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:decimal-format name="n" minus-sign="_"/><xsl:output method="text"/>
    <xsl:template match="/">
        <xsl:variable name="v"><xsl:value-of select="format-number(-2,'0','n')"/></xsl:variable>
        <xsl:message><xsl:value-of select="format-number(-3,'0','n')"/></xsl:message>
        <xsl:value-of select="$v"/>|<xsl:value-of select="format-number(-4,'0')"/>
    </xsl:template></xsl:stylesheet>"#;
    let program = compiler_program(style, true);
    let mut control = InvocationControl::unbounded();
    assert_eq!(
        execute(&program, &source, "nested", &mut control).unwrap(),
        "_2|-4"
    );
    assert_eq!(control.messages(), ["_3"]);
}

#[test]
fn named_minus_sign_products_reuse_default_product_bounds() {
    let sheet = |call| decimal_call_sheet("<xsl:decimal-format name='n' minus-sign='_'/>", call);
    for (call, expected) in [
        ("format-number(1.25*2,'000.00','n')", "002.50"),
        ("format-number(-1.25*2,'0.00','n')", "_2.50"),
        ("format-number(1.25*(-2),'0.00','n')", "_2.50"),
        ("format-number(1250*2,'#,##0.00;###.##','n')", "2,500.00"),
    ] {
        check_decimal_call(&sheet(call), expected);
    }
    for call in [
        "format-number(1*2*3,'0','n')",
        "format-number(1*-2,'0','n')",
        "format-number(1 div 2,'0','n')",
        "format-number(1*v,'0','n')",
        "format-number(1*2,'0;0;0','n')",
        "format-number(1*2,'0;','n')",
        "format-number(1*2,'0%','n')",
        "format-number(1*2,'-0','n')",
        "format-number(1*2,'0','other')",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(call))]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{call}"
        );
    }
}

#[test]
fn literal_minus_prefix_follows_the_implicit_sign() {
    let declaration = "<xsl:decimal-format name='n' minus-sign='_'/>";
    for (expression, expected) in [
        ("format-number(-2,'-0')", "--2"),
        ("format-number(-2,'-0','n')", "_-2"),
        ("format-number(-2,'_0','n')", "__2"),
        ("format-number(2,'_0','n')", "_2"),
        ("format-number(-0,'-0','n')", "-0"),
    ] {
        check_decimal_call(&decimal_call_sheet(declaration, expression), expected);
    }
    check_decimal_call(
        &decimal_call_sheet(
            "<xsl:decimal-format name='n' minus-sign='−'/>",
            "format-number(-2,'−0','n')",
        ),
        "−−2",
    );
    for expression in [
        "format-number(-2,'--0')",
        "format-number(-2,'--0','n')",
        "format-number(-2,'0_','n')",
        "format-number(-2,'!0','n')",
        "format-number(-2,'_0%','n')",
        "format-number(-2,'_0;0','n')",
        "format-number(-2*1,'-0')",
    ] {
        let style = decimal_call_sheet(declaration, expression);
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{expression}"
        );
    }
}

#[test]
fn named_separator_pair_is_scoped_to_literal_calls() {
    let decl = "<xsl:decimal-format name='eu' decimal-separator=',' grouping-separator='.'/>";
    let sheet = decimal_call_sheet(decl, "format-number(1234.4321, '###.###,###', 'eu')");
    let both = sheet.replace(
        "</xsl:template>",
        r#"|<xsl:value-of select="format-number(1234.5,'#,##0.0')"/></xsl:template>"#,
    );
    check_decimal_call(&both, "1.234,432|1,234.5");
    let bar = sheet
        .replace("separator=','", "separator='|'")
        .replace("###.###,###", "#.##0|00");
    check_decimal_call(&bar, "1.234|43");
    // Keep the picture eligible so the shared declaration validator runs.
    let duplicate = sheet
        .replace("separator=','", "separator='.'")
        .replace("###.###,###", "0");
    assert_eq!(
        selected(&[(PRINCIPAL, &duplicate)]).unwrap_err().code,
        "XTSE0020"
    );
    for other in [
        bar.replace(", 'eu'", ""),
        sheet.replace(", 'eu'", ", 'unknown'"),
        sheet.replace(", 'eu'", ", name()"),
        sheet.replace("1234.4321", "3 * 4"),
        sheet.replace("###.###,###", "0%"),
        sheet.replace(decl, &decl.repeat(2)),
        sheet.replace(
            "decimal-separator=',' grouping-separator='.'",
            "digit='!' pattern-separator=':'",
        ),
        sheet.replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn alternate_zero_family_is_local_to_one_legacy_format() {
    let declaration = "<xsl:decimal-format zero-digit='a'/>";
    let call = "format-number(0123,'0000')";
    let sheet = decimal_call_sheet(declaration, call);
    check_decimal_call(&sheet, "abcd");
    check_decimal_call(&sheet.replace("0123", "0"), "aaaa");
    check_decimal_call(
        &sheet
            .replace("0123", "0123456789")
            .replace("0000", "0000000000"),
        "abcdefghij",
    );
    check_decimal_call(&sheet.replace("'a'", "'Q'").replace("0123", "9876"), "ZYXW");
    check_decimal_call(&sheet.replace(declaration, ""), "0123");
    check_decimal_call(&sheet, "abcd");
    for other in [
        sheet.replace("'a'", "'r'"),
        sheet.replace("'a'", "'R'"),
        sheet.replace("'a'", "'aa'"),
        sheet.replace("'a'", "'é'"),
        sheet.replace("zero-digit", "name='f' zero-digit"),
        sheet.replace("zero-digit", "digit='!' zero-digit"),
        sheet.replace(declaration, &declaration.repeat(2)),
        sheet.replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn named_infinity_keeps_its_sign_and_label_local() {
    let decl = "<xsl:decimal-format name='custom' infinity='無限' minus-sign='+'/>";
    let sheet = decimal_call_sheet(decl, "format-number(-1 div 0, '0', 'custom')");
    let pair = sheet.replace(
        "</xsl:template>",
        r#"|<xsl:value-of select="format-number(-1 div 0,'0')"/></xsl:template>"#,
    );
    check_decimal_call(&pair, "+無限|-Infinity");
    check_decimal_call(&sheet.replace("-1 div", "2 div"), "無限");
    check_decimal_call(&sheet.replace("-1 div", "0 div"), "NaN");
    let bounded = |n| sheet.replace("無限", &"é".repeat(n));
    selected(&[(PRINCIPAL, &bounded(2048))]).unwrap();
    for other in [
        bounded(2049),
        sheet.replace("minus-sign='+'", "minus-sign='.'"),
        sheet.replace("infinity", "NaN"),
        sheet.replace("div 0", "div 2"),
        sheet.replace("-1 div 0", "1"),
        sheet.replace("-1 div 0", "@n div 0"),
        sheet.replace("'0', 'custom'", "'0%', 'custom'"),
        sheet.replace("'0', 'custom'", "'0', 'unknown'"),
        sheet.replace("'0', 'custom'", "'0', name()"),
        sheet.replace(decl, &decl.repeat(2)),
        sheet.replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}
