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

#[test]
fn selected_b40_mixed_descendant_union_dispatch() {
    let source = input("<r xmlns:p='urn:p' id='r'><a k='1'><a p:k='2'/></a><p:a k='3'/></r>");
    let xml = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="//a | //@*"/>|<xsl:value-of select="position()"/></xsl:template>
        <xsl:template match="*">wrong</xsl:template>
        <xsl:template match="*" priority="1">E<xsl:value-of select="position()"/>;</xsl:template>
        <xsl:template match="@*">A<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template>
        <xsl:template match="@*" priority="-1">wrong</xsl:template>
    </xsl:stylesheet>"#;
    for expr in ["//a | //@*", "//@*|//a", "//@*&#x9;|&#xA;//a"] {
        let sheet = xml.replace("//a | //@*", expr);
        for profile in [true, false] {
            let program = compiler_program(&sheet, profile);
            controls(&program, &source, "A1/6:r;E2;A3/6:1;E4;A5/6:2;A6/6:3;|1");
            controls(&program, &input("<r><b/></r>"), "|1");
        }
    }
    for expr in [
        "//a|//@id",
        "//a|//@*|//a",
        "//a[1]|//@*",
        "//p:a|//@*",
        "//a&#xA0;|//@*",
        r#"//a|//@*" mode="m"#,
    ] {
        let error = selected(&[(PRINCIPAL, &xml.replace("//a | //@*", expr))]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{expr}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    assert!(selected(&[(PRINCIPAL, &xml.replace("1.0", "2.0"))]).is_err());
}

#[test]
fn selected_b40_grouped_sibling_dispatch_collapses_shared_ancestors() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:for-each select="//center"><xsl:apply-templates select="(preceding-sibling::*|following-sibling::*)/ancestor::*[last()]/*[last()]"/>|<xsl:value-of select="name()"/></xsl:for-each>
        </xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/></xsl:template>
    </xsl:stylesheet>"#;
    let both = input("<r><group><a/><b/><center/><c/></group><last/>text<!--skip--></r>");
    let none = input("<r><group>text<center/><!--skip--></group><last/></r>");
    for arms in [
        "preceding-sibling::*|following-sibling::*",
        "following-sibling::* | preceding-sibling::*",
        "preceding-sibling::*|preceding-sibling::*",
    ] {
        let xml = sheet.replace("preceding-sibling::*|following-sibling::*", arms);
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        controls(&program, &both, "1/1:last|center");
        controls(&program, &none, "|center");
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("preceding-sibling::*", "preceding-sibling::a"),
        sheet.replace("ancestor::*[last()]", "ancestor::*[1]"),
        sheet.replace("/*[last()]", "/*[2]"),
        sheet.replace(
            "xsl:apply-templates select",
            "xsl:apply-templates mode='m' select",
        ),
        sheet.replace(
            r#"[last()]"/>"#,
            r#"[last()]"><xsl:sort select="."/></xsl:apply-templates>"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b40_ancestor_depth_grandparents() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:for-each select="//center"><xsl:apply-templates select="//*[count(ancestor::*) &gt;= 2]/../parent::*"/>|<xsl:value-of select="name()"/></xsl:for-each>
        </xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template>
    </xsl:stylesheet>"#;
    let source = input("<r><g><a><x/><y/></a><b/></g><center/></r>");
    for (depth, expected) in [
        ("2", "1/2:r;2/2:g;|center"),
        ("3", "1/1:g;|center"),
        ("4", "|center"),
    ] {
        let xml = sheet.replace("&gt;= 2", &format!("&gt;= {depth}"));
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        controls(&program, &source, expected);
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("&gt;= 2", "&gt;= 256"),
        sheet.replace("&gt;=", "&gt;"),
        sheet.replace("parent::*", "parent::g"),
        sheet.replace(
            "xsl:apply-templates select",
            "xsl:apply-templates mode='m' select",
        ),
        sheet.replace(
            r#"*"/>"#,
            r#"*"><xsl:sort select="."/></xsl:apply-templates>"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b40_branching_ancestor_children() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:for-each select="//center"><xsl:apply-templates select="ancestor::*[count(child::*) &gt; 1]/*[not(. = current()/ancestor-or-self::*)]"/>|<xsl:value-of select="name()"/></xsl:for-each>
        </xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template>
    </xsl:stylesheet>"#;
    let source = input(
        "<r><uncle>U</uncle><parent><center>T</center><cousin>T</cousin><aunt>A</aunt></parent><twin>TTA</twin></r>",
    );
    let program = selected(&[(PRINCIPAL, sheet)]).unwrap();
    controls(&program, &source, "1/2:uncle;2/2:aunt;|center");
    controls(
        &program,
        &input("<r><center>T</center><peer><a>T</a></peer></r>"),
        "|center",
    );
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("&gt; 1", "&gt; 2"),
        sheet.replace("ancestor-or-self::*", "ancestor::*"),
        sheet.replace(
            "xsl:apply-templates select",
            "xsl:apply-templates mode='m' select",
        ),
        sheet.replace(
            r#"*)]"/>"#,
            r#"*)]"><xsl:sort select="."/></xsl:apply-templates>"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b41_named_attribute_union_dispatch() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/><xsl:template match="/">
      <xsl:for-each select="r/item"><xsl:apply-templates select="@a | @b"/>|<xsl:value-of select="name()"/></xsl:for-each>
      </xsl:template><xsl:template match="@*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template>
    </xsl:stylesheet>"#;
    let source =
        input("<r xmlns:p='urn:p'><item b='B' p:a='skip' a='A'/><item b='only'/><item/></r>");
    for (arms, expected) in [
        ("@a | @b", "1/2:B;2/2:A;|item1/1:only;|item|item"),
        ("@b|@a", "1/2:B;2/2:A;|item1/1:only;|item|item"),
        ("@a|@a", "1/1:A;|item|item|item"),
    ] {
        let xml = sheet.replace("@a | @b", arms);
        controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("@a | @b", "@a|@b|@c"),
        sheet.replace("@a | @b", "@*|@b"),
        sheet.replace("@a | @b", "@a[1]|@b"),
        sheet
            .replace("@a | @b", "@p:a|@b")
            .replace("version=", "xmlns:p='urn:p' version="),
        sheet.replace("apply-templates select", "apply-templates mode='m' select"),
        sheet.replace(
            r#"@b"/>"#,
            r#"@b"><xsl:sort select="."/></xsl:apply-templates>"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b41_relative_union_filters_reverse_axis_before_normalizing() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:for-each select="//center"><xsl:apply-templates select="ARMS"/>|<xsl:value-of select="name()"/></xsl:for-each>
        </xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template>
    </xsl:stylesheet>"#;
    let source = input("<r><g><center><d><a/><b/><hit/><hit/></d></center><next/><next/></g></r>");
    let first = ".//hit/preceding-sibling::*";
    let second = "following-sibling::next/ancestor-or-self::*[2]";
    for arms in [format!("{first}|{second}"), format!("{second} | {first}")] {
        let xml = sheet.replace("ARMS", &arms);
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        controls(&program, &source, "1/4:g;2/4:a;3/4:b;4/4:hit;|center");
        controls(
            &program,
            &input("<r><center><hit/></center></r>"),
            "|center",
        );
    }
    let xml = sheet.replace("ARMS", &format!("{first}|{second}"));
    for excluded in [
        xml.replace("1.0", "2.0"),
        xml.replace("[2]", "[1]"),
        xml.replace(".//hit", ".//*"),
        xml.replace("::next", "::*"),
        xml.replace("apply-templates select", "apply-templates mode='m' select"),
        xml.replace(
            r#"[2]"/>"#,
            r#"[2]"><xsl:sort select="."/></xsl:apply-templates>"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b41_self_and_child_element_iteration() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates/></xsl:template>
        <xsl:template match="r"><xsl:for-each select="self::node()|child::*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:for-each>|<xsl:value-of select="name()"/></xsl:template>
    </xsl:stylesheet>"#;
    for arms in ["self::node()|child::*", "child::* | self::node()"] {
        let xml = sheet.replace("self::node()|child::*", arms);
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        controls(
            &program,
            &input("<r>text<a/><!--skip--><b><nested/></b><?pi skip?></r>"),
            "1/3:r;2/3:a;3/3:b;|r",
        );
        controls(&program, &input("<r>text</r>"), "1/1:r;|r");
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("child::*", "child::node()"),
        sheet.replace("child::*", "child::*|text()"),
        sheet.replace(r#"child::*">"#, r#"child::*"><xsl:sort select="."/>"#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b41_mixed_child_attribute_union() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:for-each select="r/group"><xsl:apply-templates select="ARMS"/>!<xsl:value-of select="name()"/></xsl:for-each>
        </xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template>
        <xsl:template match="@*">@<xsl:value-of select="."/>;</xsl:template>
    </xsl:stylesheet>"#;
    let source = input(
        "<r xmlns:p='urn:p'><group><a id='x|y' other='z'><n v='N' p:v='skip'/></a><a id='no'/><p:a/><b/></group></r>",
    );
    let xml = sheet.replace("ARMS", "b|a/n/@v|a/@id|a/@*|a[@id='x|y']|b|a/@id|missing");
    let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
    controls(&program, &source, "1/6:a;@x|y;@z;@N;@no;6/6:b;!group");
    controls(&program, &input("<r><group/></r>"), "!group");

    for excluded in [
        xml.replace("1.0", "2.0"),
        xml.replace("apply-templates select", "apply-templates mode='m' select"),
        xml.replace(
            r#""/>!"#,
            r#""><xsl:sort select="."/></xsl:apply-templates>!"#,
        ),
        xml.replace("missing", "missing|more"),
        xml.replace("a/n/@v", "a/n/@*"),
        xml.replace("a/n/@v", "a/n/q/@v"),
        xml.replace("a/n/@v", "a/n/@p:v"),
        xml.replace("a[@id='x|y']", "a[1]"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b41_mixed_child_descendant_dispatch() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:for-each select="r/group"><xsl:apply-templates select="ARMS"/>!<xsl:value-of select="name()"/></xsl:for-each>
        </xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template>

    </xsl:stylesheet>"#;
    let source =
        input("<r><outer/><group><inner/><direct/><box><inner/><outer/></box></group></r>");
    let xml = sheet.replace("ARMS", "*//inner | //outer | direct");
    let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
    controls(
        &program,
        &source,
        "1/4:outer;2/4:direct;3/4:inner;4/4:outer;!group",
    );
    controls(&program, &input("<r><group/></r>"), "!group");
    let overlap = sheet.replace("ARMS", "//outer|*//outer|*//outer");
    controls(
        &selected(&[(PRINCIPAL, &overlap)]).unwrap(),
        &source,
        "1/2:outer;2/2:outer;!group",
    );
    for excluded in [
        xml.replace("1.0", "2.0"),
        xml.replace("apply-templates select", "apply-templates mode='m' select"),
        xml.replace(
            r#""/>!"#,
            r#""><xsl:sort select="."/></xsl:apply-templates>!"#,
        ),
        xml.replace("*//inner", "*//inner[1]"),
        xml.replace("*//inner", "*//p:inner"),
        xml.replace("*//inner", "*//*"),
        xml.replace("direct", "a|b|c|d|e|f|g"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b41_mixed_parent_and_descendant_union() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:for-each select="r/group"><xsl:apply-templates select="ARMS"/>!<xsl:value-of select="name()"/></xsl:for-each>
        </xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template>

    </xsl:stylesheet>"#;
    let source = input(
        "<r><outside/><group><leaf/><gate/><target/><gate/><branch><d/><e><leaf/></e></branch><a><b><c/></b></a></group></r>",
    );
    let xml = sheet.replace(
        "ARMS",
        "gate/../target | a/b/c | branch//* | /r/outside | *//leaf",
    );
    let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
    controls(
        &program,
        &source,
        "1/6:outside;2/6:target;3/6:d;4/6:e;5/6:leaf;6/6:c;!group",
    );
    controls(&program, &input("<r><group/></r>"), "!group");
    controls(
        &program,
        &input("<r><group><target/><branch/></group></r>"),
        "!group",
    );
    for excluded in [
        xml.replace("1.0", "2.0"),
        xml.replace("apply-templates select", "apply-templates mode='m' select"),
        xml.replace(
            r#""/>!"#,
            r#""><xsl:sort select="."/></xsl:apply-templates>!"#,
        ),
        xml.replace("gate/../target", "gate/../../target"),
        xml.replace("gate/../target", "gate/../*"),
        xml.replace("a/b/c", "a/b/c/d"),
        xml.replace("a/b/c", "a/b/c[1]"),
        xml.replace("/r/outside", "/../outside"),
        xml.replace("*//leaf", "leaf"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}
