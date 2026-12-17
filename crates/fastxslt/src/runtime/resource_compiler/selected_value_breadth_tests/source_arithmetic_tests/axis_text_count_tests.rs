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

#[test]
fn selected_b29_following_text_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">!<xsl:value-of select="count(a/following::text())"/>;<xsl:value-of select="count(missing/following::text())"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            for (input, expected) in [
                (
                    "<r>before<a>excluded</a>one<a/>two<b>nested</b>three<!--c--><?p d?></r>",
                    "!4;0",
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
            "count(r/a/following::text())",
            "count(*/following::text())",
            "count(p:a/following::text())",
            "count(a/following::node())",
            "count(a/following::text()[1])",
            "count(//following::text()[parent::a][1])",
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
fn selected_b29_rooted_following_text_parent_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus">!<xsl:value-of select="count(//following::text()[parent::a])"/>;<xsl:value-of select="count(//following::text()[parent::missing])"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            for (input, expected) in [
                (
                    "<r><focus/><a>zero<x/>one<b>nested</b>two</a><a>three</a></r>",
                    "!4;0",
                ),
                ("<r><a>before<x/>after</a><focus/></r>", "!1;0"),
                (
                    "<r><focus/><a> <b/> </a></r>",
                    if strip.is_empty() { "!2;0" } else { "!0;0" },
                ),
                (
                    "<r xmlns:p='urn:p'><focus/><p:a>ignored</p:a><a xmlns='urn:d'>ignored</a></r>",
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
            "count(following::text()[parent::a])",
            "count(//following::text()[parent::*])",
            "count(//following::text()[parent::p:a])",
            "count(//following::text()[parent::a][1])",
            "count(//following::node()[parent::a])",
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
fn selected_b29_qualified_preceding_text_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for prefix in ["p", "alias"] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:{prefix}="urn:p" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:value-of select="count(r/{prefix}:a/preceding::text())"/>;<xsl:value-of select="count(r/{prefix}:missing/preceding::text())"/></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                for (input, expected) in [
                    (
                        "<r xmlns:q='urn:p'>before<b>nested</b><q:a>own</q:a>between<q:a>last</q:a>after</r>",
                        "!4;0",
                    ),
                    (
                        "<r xmlns:q='urn:p'> <b/> <q:a/> </r>",
                        if strip.is_empty() { "!2;0" } else { "!0;0" },
                    ),
                    ("<r xmlns:p='urn:other'>text<p:a/><a/></r>", "!0;0"),
                    (
                        "<r xmlns='urn:default' xmlns:q='urn:p'>text<q:a/></r>",
                        "!0;0",
                    ),
                    ("<r xmlns:q='urn:p'><q:a>own</q:a></r>", "!0;0"),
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
        }
        let failure =
            selected_child_program(version, "count(r/unbound:a/preceding::text())").unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0081"));
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
        for expression in [
            "count(r/a/preceding::text())",
            "count(/r/p:a/preceding::text())",
            "count(r/p:a/preceding::node())",
            "count(r/p:a/preceding::text()[1])",
            "count(r/p:a/following::text())",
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
fn selected_b29_qualified_preceding_sibling_text_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for prefix in ["p", "alias"] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:{prefix}="urn:p" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">!<xsl:value-of select="count(r/{prefix}:a/preceding-sibling::text())"/>;<xsl:value-of select="count(r/{prefix}:missing/preceding-sibling::text())"/></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                for (input, expected) in [
                    (
                        "<r xmlns:q='urn:p'>before<b>nested</b><q:a>own</q:a>between<q:a>last</q:a>after</r>",
                        "!2;0",
                    ),
                    (
                        "<r xmlns:q='urn:p'> <b/> <q:a/> </r>",
                        if strip.is_empty() { "!2;0" } else { "!0;0" },
                    ),
                    ("<r xmlns:p='urn:other'>text<p:a/><a/></r>", "!0;0"),
                    (
                        "<r xmlns='urn:default' xmlns:q='urn:p'>text<q:a/></r>",
                        "!0;0",
                    ),
                    ("<r xmlns:q='urn:p'><q:a>own</q:a></r>", "!0;0"),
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
        }
        let failure =
            selected_child_program(version, "count(r/unbound:a/preceding-sibling::text())")
                .unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0081"));
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
        for expression in [
            "count(r/a/preceding-sibling::text())",
            "count(/r/p:a/preceding-sibling::text())",
            "count(r/p:a/preceding-sibling::node())",
            "count(r/p:a/preceding-sibling::text()[1])",
            "count(r/p:a/following::text())",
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
fn selected_b29_named_ancestor_union_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a><p:a><a><b><leaf/></b></a></p:a></a> </r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("count(ancestor::a | ancestor::b)", "!3"),
                ("count(ancestor::a|ancestor::a)", "!2"),
                ("count(ancestor::leaf|ancestor::missing)", "!0"),
                (
                    "count(ancestor::a|ancestor::b|ancestor::a|ancestor::b|ancestor::r|ancestor::r|ancestor::a|ancestor::b)",
                    "!4",
                ),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//leaf">!<xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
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
            "count(ancestor::*|ancestor::a)",
            "count(ancestor::p:a|ancestor::b)",
            "count(ancestor::a[1]|ancestor::b)",
            "count(ancestor::a|self::b)",
            "count(ancestor::a|ancestor::b|ancestor::a|ancestor::b|ancestor::a|ancestor::b|ancestor::a|ancestor::b|ancestor::a)",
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
fn selected_b29_last_child_name_count() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">!<xsl:value-of select="count(a/*[last()][name()='z'])"/>;<xsl:value-of select="count(a/*[last()][name()='p:z'])"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
                ("<r><a><x/><z/> <!--c-->text</a><a><z/></a></r>", "!2;0"),
                ("<r><a><z/><x/></a><a/><a>text</a></r>", "!0;0"),
                ("<r><a><z/><x/></a><a><x/><z/></a></r>", "!1;0"),
                (
                    "<r xmlns:p='urn:p'><a><p:z/></a><p:a><z/></p:a></r>",
                    "!0;1",
                ),
                ("<r><a><z xmlns='urn:z'/></a></r>", "!1;0"),
                ("<r/>", "!0;0"),
            ] {
                let input = super::super::source_numbers::input(xml);
                measured_controls(
                    &compiled,
                    &input,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &input,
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
                        &input,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
        for expression in [
            "count(a/*[name()='z'][last()])",
            "count(a/*[1][name()='z'])",
            "count(p:a/*[last()][name()='z'])",
            "count(a/*[last()][local-name()='z'])",
            "count(a/b/*[last()][name()='z'])",
            "count(a/*[last()][name()='z'][1])",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

fn local_count_sheet(version: &str, strip: &str, path: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}
      <xsl:output method="text"/>
      <xsl:template match="/"><xsl:apply-templates select="r/e"/></xsl:template>
      <xsl:template match="e"><xsl:variable name="before" select="count({path})"/><xsl:value-of select="$before"/>;</xsl:template>
    </xsl:stylesheet>"#
    )
}

#[test]
fn local_preceding_count_uses_visible_text_before_each_focus() {
    for (strip, expected) in [("", "0;3;"), (r#"<xsl:strip-space elements="*"/>"#, "0;2;")] {
        let xml = local_count_sheet("1.0", strip, "preceding::text()");
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        let source = super::super::source_numbers::input(
            "<r a='x'><e>A</e> <b>B</b><!--x--><?p x?><e>own</e>later</r>",
        );
        let domains = [
            WorkDomain::XPathNodeVisit,
            WorkDomain::XPathOperation,
            WorkDomain::ResultNode,
        ];
        measured_controls(&compiled, &source, expected, &domains);
        assert!(
            execute(
                &compiled,
                &source,
                "cancel",
                &mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XPathNodeVisit, 2)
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

#[test]
fn local_preceding_count_keeps_other_axes_and_filters_guarded() {
    for (version, path) in [
        ("2.0", "preceding::text()"),
        ("1.0", "preceding::node()"),
        ("1.0", "preceding::text()[1]"),
        ("1.0", "following::text()"),
    ] {
        let xml = local_count_sheet(version, "", path);
        let failure = selected(&[(PRINCIPAL, &xml)]).unwrap_err();
        assert_eq!(failure.category, FailureCategory::Unsupported);
        assert_eq!(failure.code, "FXAR0031");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}

fn reverse_value_sheet(version: &str, initial: &str, expr: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
    <xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/e"/></xsl:template>
    <xsl:template match="e"><xsl:variable name="n" select="{initial}"/>[<xsl:value-of select="{expr}"/>]</xsl:template>
    </xsl:stylesheet>"#
    )
}

#[test]
fn local_preceding_variable_distinguishes_numeric_and_string_predicates() {
    let source =
        super::super::source_numbers::input("<r><e/>A<b>B</b><!--ignored-->C<e>own</e></r>");
    for (initial, expected) in [
        ("1", "[][C]"),
        ("2", "[][B]"),
        ("4", "[][]"),
        ("count(preceding::text())", "[][A]"),
        ("'1'", "[][A]"),
        ("''", "[][]"),
    ] {
        let xml = reverse_value_sheet("1.0", initial, "preceding::text()[$n]");
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        measured_controls(
            &compiled,
            &source,
            expected,
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XPathOperation,
                WorkDomain::ResultNode,
            ],
        );
    }
}

#[test]
fn local_preceding_variable_checks_visibility_and_refuses_adjacent_forms() {
    for (version, expr, code) in [
        ("1.0", "preceding::text()[$unknown]", "XPST0008"),
        ("2.0", "preceding::text()[$n]", "FXAR0031"),
        ("1.0", "preceding::text()[position() = $n]", "FXAR0031"),
        ("1.0", "preceding::text()[$n + 1]", "FXAR0031"),
        ("1.0", "following::text()[$n]", "FXAR0031"),
    ] {
        let xml = reverse_value_sheet(version, "'1'", expr);
        let failure = selected(&[(PRINCIPAL, &xml)]).unwrap_err();
        assert_eq!(failure.code, code, "{expr}");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}
