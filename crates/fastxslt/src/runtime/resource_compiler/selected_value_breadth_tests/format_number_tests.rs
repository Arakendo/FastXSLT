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
