//! Bounded union dispatch: order, identity, focus and controls.
use super::*;

#[test]
fn selected_b27_absolute_child_path_union_dispatch() {
    let source = input(
        "<r xmlns:p='urn:p'> <right><c id='B'/></right><left><p:a id='wrong'/><a id='A'/></left><focus/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |selection: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:apply-templates select="{selection}"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:template></xsl:stylesheet>"#
                )
            };
            for (selection, expected) in [
                ("/r/left/a|/r/right/c", "1/2:B;2/2:A;|focus"),
                (" /r/right/c | /r/left/a ", "1/2:B;2/2:A;|focus"),
                ("/r/left/a|/r/left/a", "1/1:A;|focus"),
                ("/missing|/absent", "|focus"),
                (
                    "/r/left/a|/r/left/a|/r/left/a|/r/left/a|/r/left/a|/r/left/a|/r/left/a|/r/left/a",
                    "1/1:A;|focus",
                ),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(selection))]).unwrap();
                controls(&compiled, &source, expected);
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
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
            for excluded in [
                "../left/a|/r/right/c",
                "/r/*|/r/right/c",
                "/r/left/a[1]|/r/right/c",
                "/r/left/@a|/r/right/c",
                "/r/p:a|/r/right/c",
                "//a|/r/right/c",
                "/r/left/a|",
                "/a/b/c/d/e/f/g/h/i|/r/right/c",
                "/a|/a|/a|/a|/a|/a|/a|/a|/a",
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
fn selected_b27_relative_child_path_union_dispatch() {
    let source = input(
        "<r xmlns:p='urn:p'> <right><c id='B'/></right><left><p:a id='wrong'/><a id='A'/></left></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |selection: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{selection}"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:template></xsl:stylesheet>"#
                )
            };
            for (selection, expected) in [
                ("left/a|/r/right/c", "1/2:B;2/2:A;|r"),
                ("/r/right/c | left/a", "1/2:B;2/2:A;|r"),
                ("left/a|right/c", "1/2:B;2/2:A;|r"),
                ("./left/a|right/c", "1/2:B;2/2:A;|r"),
                ("left/a|./right/c|./left/a|right/c", "1/2:B;2/2:A;|r"),
                ("./left/a|/r/left/a", "1/1:A;|r"),
                ("left/a|/r/left/a", "1/1:A;|r"),
                ("missing|/absent", "|r"),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(selection))]).unwrap();
                controls(&compiled, &source, expected);
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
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
            for excluded in [
                "../a|/r/right/c",
                "././left/a|right/c",
                "/./left/a|right/c",
                "./left/a[1]|right/c",
                "left/*|right/c",
                "left/a[1]|right/c",
                "left/@a|right/c",
                "left/p:a|right/c",
                ".//a|right/c",
                "left/a|",
                "a/b/c/d/e/f/g/h/i|right/c",
                "a|a|a|a|a|a|a|a|a",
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
fn selected_b27_ancestral_union_dispatch() {
    let source = input(
        "<r><a id='A'> <b id='B'><a id='C'><p:a xmlns:p='urn:p' id='wrong'><focus id='F'/></p:a></a></b></a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |selection: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//focus"><xsl:apply-templates select="{selection}"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:template></xsl:stylesheet>"#
                )
            };
            for (selection, expected) in [
                ("ancestor::b|ancestor::a", "1/3:A;2/3:B;3/3:C;|focus"),
                ("ancestor::a|ancestor::a", "1/2:A;2/2:C;|focus"),
                (
                    "ancestor-or-self::focus|ancestor-or-self::a",
                    "1/3:A;2/3:C;3/3:F;|focus",
                ),
                ("ancestor::a|ancestor-or-self::a", "1/2:A;2/2:C;|focus"),
                ("ancestor::focus|ancestor-or-self::missing", "|focus"),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(selection))]).unwrap();
                controls(&compiled, &source, expected);
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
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
            for excluded in [
                "ancestor::*|ancestor::b",
                "ancestor::p:a|ancestor::b",
                "ancestor::a[1]|ancestor::b",
                "ancestor::a/@id|ancestor::b",
                "ancestor::a|self::b",
                "ancestor::a|",
                "ancestor::a|ancestor::a|ancestor::a|ancestor::a|ancestor::a|ancestor::a|ancestor::a|ancestor::a|ancestor::a",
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
fn selected_b27_forward_union_dispatch() {
    let source = input(
        "<r id='R'> <b id='B'/><a id='A'><a id='C'/></a><p:a xmlns:p='urn:p' id='wrong'><a id='D'/></p:a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |selection: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{selection}"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:template></xsl:stylesheet>"#
                )
            };
            for (selection, expected) in [
                ("child::a|child::b", "1/2:B;2/2:A;|r"),
                ("descendant::a|descendant::b", "1/4:B;2/4:A;3/4:C;4/4:D;|r"),
                ("child::a|descendant::a", "1/3:A;2/3:C;3/3:D;|r"),
                (
                    "descendant-or-self::r|descendant-or-self::a",
                    "1/4:R;2/4:A;3/4:C;4/4:D;|r",
                ),
                ("child::missing|descendant-or-self::absent", "|r"),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(selection))]).unwrap();
                controls(&compiled, &source, expected);
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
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
            for excluded in [
                "child::*|descendant::b",
                "descendant::p:a|child::b",
                "descendant::a[1]|child::b",
                "descendant::a/@id|child::b",
                "child::a|ancestor::b",
                "descendant::a|",
                "child::a|child::a|child::a|child::a|child::a|child::a|child::a|child::a|child::a",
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
fn selected_b27_named_sibling_union_dispatch() {
    let source = input(
        "<r xmlns:p='urn:p'> <a id='A'/><b id='B'/><a id='C'/><p:a id='wrong'/><focus/><b id='D'/><a id='E'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |selection: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:apply-templates select="{selection}"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:template></xsl:stylesheet>"#
                )
            };
            for (selection, expected) in [
                (
                    "following-sibling::b|preceding-sibling::a",
                    "1/3:A;2/3:C;3/3:D;|focus",
                ),
                (
                    "preceding-sibling::a|preceding-sibling::a",
                    "1/2:A;2/2:C;|focus",
                ),
                (
                    "following-sibling::a|preceding-sibling::a",
                    "1/3:A;2/3:C;3/3:E;|focus",
                ),
                (
                    "following-sibling::a|following-sibling::b",
                    "1/2:D;2/2:E;|focus",
                ),
                (
                    "preceding-sibling::focus|following-sibling::missing",
                    "|focus",
                ),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(selection))]).unwrap();
                controls(&compiled, &source, expected);
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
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
            for excluded in [
                "preceding-sibling::a|following-sibling::*",
                "preceding-sibling::p:a|following-sibling::b",
                "preceding-sibling::a[1]|following-sibling::b",
                "preceding-sibling::a/@id|following-sibling::b",
                "preceding-sibling::a|self::b",
                "preceding-sibling::a|",
                "preceding-sibling::a|preceding-sibling::a|preceding-sibling::a|preceding-sibling::a|preceding-sibling::a|preceding-sibling::a|preceding-sibling::a|preceding-sibling::a|preceding-sibling::a",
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
fn selected_b27_root_descendant_union_dispatch() {
    let source = input(
        "<r id='R'> <a id='A'/><g><focus/><b id='B'/><a id='C'/><p:a xmlns:p='urn:p' id='wrong'/></g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |selection: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/g/focus"><xsl:apply-templates select="{selection}"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:template></xsl:stylesheet>"#
                )
            };
            for (selection, expected) in [
                ("//a", "1/2:A;2/2:C;|focus"),
                ("//missing", "|focus"),
                ("//b|//a", "1/3:A;2/3:B;3/3:C;|focus"),
                ("//a|//a", "1/2:A;2/2:C;|focus"),
                ("//a|//r", "1/3:R;2/3:A;3/3:C;|focus"),
                ("//missing|//absent", "|focus"),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(selection))]).unwrap();
                controls(&compiled, &source, expected);
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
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
            for excluded in [
                "//a|b",
                "//a|/r/b",
                "//*|//b",
                "//p:a|//b",
                "//a[1]|//b",
                "//a/@id|//b",
                "//a|",
                "//a|//a|//a|//a|//a|//a|//a|//a|//a",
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
