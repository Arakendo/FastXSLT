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

#[test]
fn selected_b25_numeric_string_predicate() {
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
                ("3.0='3.0'", "first"),
                ("'3'=3.0", "first"),
                ("-0='0'", "first"),
                (".5='0.50'", "first"),
                ("1!='invalid'", "first"),
                ("0!=''", "first"),
                ("2='3'", ""),
                ("0='invalid'", ""),
                ("0=''", ""),
                ("'3'!=3", ""),
            ] {
                let expr = format!("a[{predicate}]");
                let compiled = selected(&[(PRINCIPAL, &sheet(&expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "numeric-string-predicate",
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
                "a[3=b/c]",
                "a[3=$v]",
                "a[3='3' and true()]",
                "a[3='3']/b",
                "a[3='3'][1]",
                "*[3='3']",
                "a[3&lt;'4']",
                "a[1e2='100']",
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
fn selected_b25_missing_attribute_last() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for expr in ["*[not(@test)][last()]", "*[not(@test)][last()=position()]"] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                for (xml, expected) in [
                    (
                        "<r> <a>first</a><b>last</b><c test=''>excluded</c></r>",
                        "last",
                    ),
                    (
                        "<r xmlns:p='urn:p'><a>first</a><p:b p:test='yes'>qualified</p:b><c test='yes'>excluded</c></r>",
                        "qualified",
                    ),
                    ("<r><a test=''/><b test='yes'/></r>", ""),
                    ("<r/>", ""),
                    ("<r><a>one<b>two</b>three</a></r>", "onetwothree"),
                ] {
                    let input = super::super::source_numbers::input(xml);
                    assert_eq!(
                        execute(
                            &compiled,
                            &input,
                            "missing-last",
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
            }
            for excluded in [
                "*[not(@test)][1]",
                "*[not(@test)][position()=last()]",
                "*[not(@p:test)][last()]",
                "*[not(@*)][last()]",
                "a[not(@test)][last()]",
                "*[not(@test)][last()]/a",
                "*[not(@test)][last()][1]",
                "*[not(@test='yes')][last()]",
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
fn selected_b25_following_boolean_predicate() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for predicate in [
                "true()=following-sibling::*",
                "following-sibling::*=true()",
                "false()!=following-sibling::*",
                "following-sibling::*!=false()",
            ] {
                let expr = format!("a[{predicate}]");
                let compiled = selected(&[(PRINCIPAL, &sheet(&expr))]).unwrap();
                for (xml, expected) in [
                    ("<r><a>first</a><a>second</a><a>last</a></r>", "first"),
                    ("<r><a>yes</a><b/></r>", "yes"),
                    (
                        "<r xmlns:p='urn:p'><p:a>wrong</p:a><a>yes</a><p:b/></r>",
                        "yes",
                    ),
                    ("<r><a>no</a> text<!--c--><?pi x?></r>", ""),
                    ("<r><g><a>nested</a><b/></g><a>no</a></r>", ""),
                    ("<r/>", ""),
                ] {
                    let input = super::super::source_numbers::input(xml);
                    assert_eq!(
                        execute(
                            &compiled,
                            &input,
                            "following-boolean",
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
            }
            for expr in [
                "a[false()=following-sibling::*]",
                "a[true()!=following-sibling::*]",
                "a[true()=following-sibling::b]",
                "a[true()=following-sibling::node()]",
                "a[true()=descendant::*]",
                "a[true()=following-sibling::*]/b",
                "*[true()=following-sibling::*]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(expr))]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}

#[test]
fn selected_b25_descendant_string_comparison() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (predicate, xml, expected) in [
                (
                    "descendant::*='target'",
                    "<r><a>target</a><a><b>miss</b><c>target</c></a><a><b>target</b></a></r>",
                    "misstarget",
                ),
                (
                    "'target'=descendant::*",
                    "<r xmlns:p='urn:p'><a><p:b>target</p:b></a></r>",
                    "target",
                ),
                (
                    "descendant::*!='target'",
                    "<r><a>target</a><a><b>miss</b><c>target</c></a></r>",
                    "misstarget",
                ),
                ("'target'!=descendant::*", "<r><a><b>target</b></a></r>", ""),
                ("descendant::*='target'", "<r><a>target</a></r>", ""),
                ("descendant::*!='target'", "<r><a>other</a></r>", ""),
                ("descendant::*='雪😀'", "<r><a><b>雪😀</b></a></r>", "雪😀"),
            ] {
                let expr = format!("a[{predicate}]");
                let compiled = selected(&[(PRINCIPAL, &sheet(&expr))]).unwrap();
                let input = super::super::source_numbers::input(xml);
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "descendant-string",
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
            for expr in [
                "a[descendant::b='target']",
                "a[descendant::*=$v]",
                "a[descendant::*=3]",
                "a[descendant::*='target' or @x]",
                "a[descendant::*='target']/b",
                "*[descendant::*='target']",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(expr))]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}

#[test]
fn selected_b25_following_numeric_comparison() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (predicate, xml, expected) in [
                (
                    "3=following-sibling::*",
                    "<r><a>first</a><b>invalid</b><c>03</c></r>",
                    "first",
                ),
                (
                    "following-sibling::*=3",
                    "<r xmlns:p='urn:p'><a>first</a><p:b> 3 </p:b></r>",
                    "first",
                ),
                (
                    "3!=following-sibling::*",
                    "<r><a>first</a><b>invalid</b><c>3</c></r>",
                    "first",
                ),
                ("following-sibling::*!=3", "<r><a>first</a><b>3</b></r>", ""),
                (
                    "following-sibling::*=3",
                    "<r><a>first</a><b>invalid</b></r>",
                    "",
                ),
                (
                    "0=following-sibling::*",
                    "<r><a>first</a><b>-0</b></r>",
                    "first",
                ),
                (
                    "-2=following-sibling::*",
                    "<r><a>first</a><b>-2</b></r>",
                    "first",
                ),
                (
                    "3!=following-sibling::*",
                    "<r><a>first</a>3<!--3--></r>",
                    "",
                ),
            ] {
                let expr = format!("a[{predicate}]");
                let compiled = selected(&[(PRINCIPAL, &sheet(&expr))]).unwrap();
                let input = super::super::source_numbers::input(xml);
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "following-number",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected,
                    "{predicate}"
                );
                if !expected.is_empty() {
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[
                            WorkDomain::XPathNodeVisit,
                            WorkDomain::XdmStringValueNode,
                            WorkDomain::ResultNode,
                        ],
                    );
                }
            }
            for expr in [
                "a[3=following-sibling::b]",
                "a[3=descendant::*]",
                "a[3.5=following-sibling::*]",
                "a[+3=following-sibling::*]",
                "a[2147483648=following-sibling::*]",
                "a[$v=following-sibling::*]",
                "a[3&lt;following-sibling::*]",
                "a[3=following-sibling::*]/b",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(expr))]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}

#[test]
fn selected_b25_sibling_descendant_string_equality() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:text>prefix:</xsl:text><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for predicate in [
                "following-sibling::*=descendant::*",
                "descendant::* = following-sibling::*",
            ] {
                let compiled =
                    selected(&[(PRINCIPAL, &sheet(&format!("a[{predicate}]")))]).unwrap();
                for (xml, expected) in [
                    ("<r><a><d>target</d></a><b>target</b></r>", "target"),
                    (
                        "<r><a><d>miss</d><e>target</e></a><b>other</b><c>target</c></r>",
                        "misstarget",
                    ),
                    (
                        "<r xmlns:p='urn:p'><a><p:d>tar<e>get</e></p:d></a><p:b>target</p:b></r>",
                        "target",
                    ),
                    ("<r><a>selected<d/></a><b/></r>", "selected"),
                    ("<r><a><d>03</d></a><b>3</b></r>", ""),
                    ("<r><a><d>target</d></a></r>", ""),
                    ("<r><a/><b/></r>", ""),
                    ("<r><a>target</a><b>target</b></r>", ""),
                    (
                        "<r><a>selected<d> </d></a><b/></r>",
                        if strip.is_empty() { "" } else { "selected" },
                    ),
                ] {
                    let source = super::super::source_numbers::input(xml);
                    let expected = format!("prefix:{expected}");
                    assert_eq!(
                        execute(
                            &compiled,
                            &source,
                            "sibling-equality",
                            &mut InvocationControl::unbounded()
                        )
                        .unwrap(),
                        expected,
                        "{xml}, {predicate}, {strip}"
                    );
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &source,
                        &expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
                let reference =
                    selected(&[(PRINCIPAL, &sheet("a[3=following-sibling::*]"))]).unwrap();
                sibling_string_runtime_controls(&compiled, &reference);
            }
            for expr in [
                "a[following-sibling::*!=descendant::*]",
                "a[following-sibling::*&lt;descendant::*]",
                "a[following-sibling::b=descendant::*]",
                "a[following-sibling::*=descendant::b]",
                "a[preceding-sibling::*=descendant::*]",
                "a[following-sibling::*=$v]",
                "a[following-sibling::*=descendant::* or @x]",
                "a[following-sibling::*=descendant::*]/b",
                "*[following-sibling::*=descendant::*]",
                "p:a[following-sibling::*=descendant::*]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(expr))]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}

fn sibling_string_runtime_controls(compiled: &StylesheetProgram, reference: &StylesheetProgram) {
    let source =
        super::super::source_numbers::input("<r><a><d>tar<e>get</e></d></a><b>target</b></r>");
    super::super::source_arithmetic::measured_controls(
        compiled,
        &source,
        "prefix:target",
        &[
            WorkDomain::XPathNodeVisit,
            WorkDomain::XPathOperation,
            WorkDomain::XdmStringValueNode,
            WorkDomain::ResultNode,
        ],
    );
    for at in [0, 1] {
        let error = execute(
            compiled,
            &source,
            "c03-mid-string",
            &mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::XdmStringValueNode, at),
        )
        .unwrap_err();
        assert!(error.contains("FXCT0001"), "{error}");
        assert!(error.contains("c03-mid-string"), "{error}");
        // Preserve the shared request/domain-scoped control diagnostic;
        // that existing translator does not attach a source location.
        let reference_error = execute(
            reference,
            &source,
            "c03-mid-string",
            &mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::XdmStringValueNode, at),
        )
        .unwrap_err();
        assert_eq!(error, reference_error);
        assert!(error.contains("XdmStringValueNode"), "{error}");
    }
    assert_eq!(
        execute(
            compiled,
            &source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "prefix:target"
    );
}

#[test]
fn selected_b26_c01_descendant_string_controls() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (predicate, matches) in [
                ("descendant::*='absent'", false),
                ("'absent'=descendant::*", false),
                ("descendant::*!='payloadnested'", true),
                ("'payloadnested'!=descendant::*", true),
                ("descendant::*='payloadnested'", true),
                ("'payloadnested'=descendant::*", true),
            ] {
                let sheet = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:text>prefix:</xsl:text><xsl:value-of select="a[{predicate}]"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
                let source = super::super::source_numbers::input(
                    "<r> <a><b>payload<!--ignored--><?pi ignored?><c>nested</c></b></a> </r>",
                );
                let expected = if matches {
                    "prefix:payloadnested"
                } else {
                    "prefix:"
                };
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XdmStringValueNode,
                        WorkDomain::ResultNode,
                    ],
                );
                let error = execute(
                    &compiled,
                    &source,
                    "zero-string",
                    &mut InvocationControl::new(
                        CancellationToken::new(),
                        WorkLimits {
                            xdm_string_value_nodes: 0,
                            ..WorkLimits::unbounded()
                        },
                    ),
                )
                .unwrap_err();
                assert!(error.contains("FXCT0002"), "{error}");
                assert!(error.contains("XdmStringValueNode"), "{error}");
                for at in [0, 1, 2] {
                    let error = execute(
                        &compiled,
                        &source,
                        "mid-string",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, at),
                    )
                    .unwrap_err();
                    assert!(error.contains("FXCT0001"), "{error}");
                    assert!(error.contains("mid-string"), "{error}");
                    assert!(error.contains("XdmStringValueNode"), "{error}");
                }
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
        }
    }
}

#[test]
fn selected_b27_named_child_integer_predicate() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (xml, expected) in [
                (
                    "<r><a><div>bad</div><div>9</div></a><a><div>9</div></a></r>",
                    "bad9",
                ),
                ("<r><a><div>0<b>9</b></div></a></r>", "09"),
                ("<r><a><div>9<!--ignore--><?pi ignore?></div></a></r>", "9"),
                ("<r><a><div>+9</div></a></r>", ""),
                ("<r><a><div>8</div></a></r>", ""),
                ("<r><a/><a xmlns:p='urn:p'><p:div>9</p:div></a></r>", ""),
            ] {
                for expr in ["a[div=9]", "a[9 = div]"] {
                    let sheet = format!(
                        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:text>prefix:</xsl:text><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                    );
                    let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
                    let source = super::super::source_numbers::input(xml);
                    let expected = format!("prefix:{expected}");
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &source,
                        &expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                    if xml.contains("<div>") {
                        super::super::source_arithmetic::measured_controls(
                            &compiled,
                            &source,
                            &expected,
                            &[WorkDomain::XdmStringValueNode],
                        );
                        assert!(
                            execute(
                                &compiled,
                                &source,
                                "string-cancel",
                                &mut InvocationControl::unbounded()
                                    .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
                            )
                            .unwrap_err()
                            .contains("FXCT0001")
                        );
                    }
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
            }
            for expr in [
                "a[*=9]",
                "a[div!=9]",
                "a[div=9.5]",
                "a[div=+9]",
                "a[div=2147483648]",
                "a[p:div=9]",
                "a[@div=9]",
                "a[div=9]/b",
            ] {
                let sheet = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:template match="/"><xsl:value-of select="{expr}"/></xsl:template></xsl:stylesheet>"#
                );
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}
