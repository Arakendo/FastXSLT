use super::*;

#[test]
fn selected_b28_literal_boolean_string_value() {
    let source = super::super::source_numbers::input("<r/>");
    let program = |version: &str, expression: &str| {
        selected(&[(
            PRINCIPAL,
            &format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">!<xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            ),
        )])
    };
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("string(boolean(0))", "!false"),
            ("string(boolean(-0))", "!false"),
            ("string(boolean(1))", "!true"),
            ("string(boolean(-1))", "!true"),
            ("string(boolean(2147483647))", "!true"),
            ("string(boolean(-2147483648))", "!true"),
        ] {
            let compiled = program(version, expression).unwrap();
            super::super::source_arithmetic::measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::ResultNode],
            );
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::ResultNode, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &source,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "string(boolean(+1))",
            "string(boolean(2147483648))",
            "string(boolean(1.0))",
            "string(boolean('0'))",
            "string(boolean(r))",
            "string(boolean($v))",
            "string(boolean(1+1))",
            "string(not(0))",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}
