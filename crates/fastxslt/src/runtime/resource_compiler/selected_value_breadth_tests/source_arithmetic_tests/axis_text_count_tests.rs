use super::*;

#[test]
fn selected_b28_following_sibling_text_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:value-of select="count(r/a/following-sibling::text())"/>;<xsl:value-of select="count(r/missing/following-sibling::text())"/></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            for (input, expected) in [
                (
                    "<r>before<a/>one<a/>two<b>nested</b>three<!--c--><?p d?></r>",
                    "!3;0",
                ),
                (
                    "<r><a/> <b/> </r>",
                    if strip.is_empty() { "!2;0" } else { "!0;0" },
                ),
                ("<r xmlns:p='urn:p'><p:a/>ignored</r>", "!0;0"),
                ("<r><a><b>nested</b></a></r>", "!0;0"),
            ] {
                let source = super::super::source_numbers::input(input);
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
        }
        for expression in [
            "count(/r/a/following-sibling::text())",
            "count(r/*/following-sibling::text())",
            "count(r/p:a/following-sibling::text())",
            "count(r/a/preceding-sibling::text())",
            "count(r/a/following-sibling::node())",
            "count(r/a/following-sibling::text()[1])",
            "count(a/b/c/d/e/f/g/h/i/following-sibling::text())",
        ] {
            assert_eq!(
                selected_child_program(version, expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b28_named_origin_child_node_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">!<xsl:value-of select="count(a/child::node())"/>;<xsl:value-of select="count(missing/child::node())"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            for (input, expected) in [
                (
                    "<r><a id='not-child'>text<b><c/></b><!--c--><?p d?></a><a><z/></a></r>",
                    "!5;0",
                ),
                (
                    "<r><a> <b/> </a></r>",
                    if strip.is_empty() { "!3;0" } else { "!1;0" },
                ),
                (
                    "<r xmlns:p='urn:p'><p:a><b/></p:a><a xmlns='urn:d'><b/></a></r>",
                    "!0;0",
                ),
                ("<r><a id='x'/></r>", "!0;0"),
            ] {
                let source = super::super::source_numbers::input(input);
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
        }
        for expression in [
            "count(r/a/child::node())",
            "count(*/child::node())",
            "count(p:a/child::node())",
            "count(a/child::node()[1])",
            "count(//child::node()[parent::a][1])",
        ] {
            assert_eq!(
                selected_child_program(version, expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b28_rooted_child_node_parent_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="focus">!<xsl:value-of select="count(//child::node()[parent::a])"/>;<xsl:value-of select="count(//child::node()[parent::missing])"/></xsl:for-each></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            for (input, expected) in [
                (
                    "<r><focus/><a id='not-child'>text<b><c/></b><!--c--><?p d?><a><z/></a></a></r>",
                    "!6;0",
                ),
                (
                    "<r><focus/><a> <b/> </a></r>",
                    if strip.is_empty() { "!3;0" } else { "!1;0" },
                ),
                (
                    "<r xmlns:p='urn:p'><focus/><p:a><b/></p:a><a xmlns='urn:d'><b/></a></r>",
                    "!0;0",
                ),
                ("<r><focus/><a id='x'/></r>", "!0;0"),
            ] {
                let source = super::super::source_numbers::input(input);
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
        }
        for expression in [
            "count(//following::node()[parent::a])",
            "count(//child::node()[parent::*])",
            "count(//child::node()[parent::p:a])",
            "count(//child::node()[parent::a][1])",
            "count(child::node()[parent::a])",
        ] {
            assert_eq!(
                selected_child_program(version, expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b28_rooted_self_node_parent_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="focus">!<xsl:value-of select="count(//self::node()[parent::a])"/>;<xsl:value-of select="count(//self::node()[parent::missing])"/></xsl:for-each></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            for (input, expected) in [
                (
                    "<r><focus/><a id='not-child'>text<b><c/></b><!--c--><?p d?><a><z/></a></a></r>",
                    "!6;0",
                ),
                (
                    "<r><focus/><a> <b/> </a></r>",
                    if strip.is_empty() { "!3;0" } else { "!1;0" },
                ),
                (
                    "<r xmlns:p='urn:p'><focus/><p:a><b/></p:a><a xmlns='urn:d'><b/></a></r>",
                    "!0;0",
                ),
                ("<r><focus/><a id='x'/></r>", "!0;0"),
            ] {
                let source = super::super::source_numbers::input(input);
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
        }
        for expression in [
            "count(//following::node()[parent::a])",
            "count(//self::node()[parent::*])",
            "count(//self::node()[parent::p:a])",
            "count(//self::node()[parent::a][1])",
            "count(self::node()[parent::a])",
        ] {
            assert_eq!(
                selected_child_program(version, expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}
