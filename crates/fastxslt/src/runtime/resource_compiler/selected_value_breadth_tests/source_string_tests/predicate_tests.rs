//! Bounded source-axis existence predicates; shared `XPath` evaluation.
use super::*;

#[test]
fn selected_b25_explicit_child_existence() {
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a>wrong<p:b/></a><a>nested<c><b/></c></a><a>first<b/></a><a>second<b>text</b></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (expr, expected) in [
                ("a[child::b]", "first"),
                ("a[child::c]", "nested"),
                ("a[child::missing]", ""),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "exists",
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
                "a[child::*]",
                "a[child::p:b]",
                "a[child::b]/c",
                "a[child::b][1]",
                "a[child::b/c]",
                "a[descendant::b]",
                "*[child::b]",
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
fn selected_b25_ancestor_existence() {
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a>self</a><b><g><a>nested</a></g><a>later</a></b><p:b><a>qualified</a></p:b></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expr}"/></xsl:template></xsl:stylesheet>"#
                )
            };
            for (expr, expected) in [
                ("//a[ancestor::b]", "nested"),
                ("//a[ancestor-or-self::a]", "self"),
                ("//a[ancestor::a]", ""),
                ("//a[ancestor-or-self::b]", "nested"),
                ("//a[ancestor::missing]", ""),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "ancestors",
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
                "//a[ancestor::*]",
                "//a[ancestor::p:b]",
                "//a[ancestor::b]/c",
                "//a[ancestor::b][1]",
                "//a[parent::b]/c",
                "//*[ancestor::b]",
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
fn selected_b25_attribute_existence() {
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a>absent</a><a p:b=''>qualified</a><a b=''>empty</a><a b='value'>later</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expr}"/></xsl:template></xsl:stylesheet>"#
                )
            };
            for (expr, expected) in [
                ("//a[attribute::b]", "empty"),
                ("//a[attribute::missing]", ""),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "attributes",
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
                "//a[attribute::*]",
                "//a[attribute::p:b]",
                "//a[attribute::b]/c",
                "//a[attribute::b][1]",
                "//a[attribute::b='value']",
                "//*[attribute::b]",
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
fn selected_b25_descendant_self_existence() {
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a>self</a><a><p:b>qualified</p:b></a><a><g><b>deep</b></g></a><b>outside</b><a><b>later</b></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (expr, expected) in [
                ("a[descendant-or-self::a]", "self"),
                ("a[descendant-or-self::b]", "deep"),
                ("a[descendant-or-self::missing]", ""),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "descendants",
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
                "a[descendant-or-self::*]",
                "a[descendant-or-self::p:b]",
                "a[descendant-or-self::b]/c",
                "a[descendant-or-self::b][1]",
                "a[descendant::b]",
                "*[descendant-or-self::b]",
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
fn selected_b25_parent_existence() {
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a>outside</a><b><g><a>grandparent</a></g><a>direct</a><a>later</a></b><p:b><a>qualified</a></p:b></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expr}"/></xsl:template></xsl:stylesheet>"#
                )
            };
            for (expr, expected) in [
                ("//a[parent::b]", "direct"),
                ("//a[parent::a]", ""),
                ("//a[parent::missing]", ""),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "parents",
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
                "//a[parent::*]",
                "//a[parent::p:b]",
                "//a[parent::b]/c",
                "//a[parent::b][1]",
                "//a[parent::b='value']",
                "//*[parent::b]",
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
fn selected_b25_literal_boolean_predicate() {
    let input = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <p:a>wrong</p:a><a>first</a><a>second</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (predicate, expected) in [
                ("true()=4", "first"),
                ("true()='text'", "first"),
                ("false()=0", "first"),
                ("0=false()", "first"),
                ("false()=''", "first"),
                ("'text'!=false()", "first"),
                ("true()=0", ""),
                ("false()='text'", ""),
                ("true()!=1", ""),
            ] {
                let expr = format!("a[{predicate}]");
                let compiled = selected(&[(PRINCIPAL, &sheet(&expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "boolean-predicate",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected,
                    "{expr}"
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
                "a[true()=b]",
                "a[true()=$v]",
                "a[true()=1 and true()]",
                "a[true()=1]/b",
                "a[true()=1][1]",
                "*[true()=1]",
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
