//! Constant-expression positions using shared `XPath` semantics.
use super::*;

#[test]
fn selected_b25_number_literal_position() {
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a>one</a><p:a>wrong</p:a><a>t<b>w</b>o</a><a>three</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (expr, expected) in [
                ("a[number('1')]", "one"),
                ("a[number('2')]", "two"),
                ("a[number(&quot;3&quot;)]", "three"),
                ("a[number('1024')]", ""),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "number-position",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for excluded in [
                "a[number('0')]",
                "a[number('-1')]",
                "a[number('1.5')]",
                "a[number('NaN')]",
                "a[number('1025')]",
                "a[number($v)]",
                "a[number('1')]/b",
                "a[number('1')][1]",
                "*[number('1')]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{excluded}"
                );
            }
        }
    }
}

#[test]
fn selected_b25_floor_literal_position() {
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a>one</a><p:a>wrong</p:a><a>t<b>w</b>o</a><a>three</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (expr, expected) in [
                ("a[floor(1)]", "one"),
                ("a[floor(2)]", "two"),
                ("a[floor(1+1)]", "two"),
                ("a[floor(3)]", "three"),
                ("a[floor(1024)]", ""),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "floor-position",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for excluded in [
                "a[floor(0)]",
                "a[floor(-1)]",
                "a[floor(1.5)]",
                "a[floor(NaN)]",
                "a[floor(1025)]",
                "a[floor($v)]",
                "a[floor(1)]/b",
                "a[floor(1)][1]",
                "*[floor(1)]",
                "a[ceiling(2)]",
                "a[floor(b)]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{excluded}"
                );
            }
        }
    }
}

#[test]
fn selected_b25_bounded_arithmetic_positions() {
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <p:a>wrong</p:a><a>one</a><a>two</a><a>three</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (predicate, expected) in [
                ("(((((2*10)-4)+9) div 5) mod 3 )", "two"),
                ("(((((2*10)-4)+9) div 5) mod floor(3))", "two"),
                ("1+2*1", "three"),
                ("(1+2)*1", "three"),
                ("floor((2+2) div 2)", "two"),
                ("100*100 div 100", ""),
            ] {
                let expr = format!("a[{predicate}]");
                let compiled = selected(&[(PRINCIPAL, &sheet(&expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "arithmetic-position",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for predicate in [
                "3 div 2",
                "1 div 0",
                "101-100",
                "1+1+1+1+1+1+1",
                "floor(2.5)",
                "1e0+1",
                "b+1",
                "$v+1",
                "100*100",
                "(((((((((1+1)))))))))",
            ] {
                let expr = format!("a[{predicate}]");
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(&expr))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
            for expr in ["*[1+1]", "a[1+1]/b", "a[1+1][1]"] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(expr))]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}
