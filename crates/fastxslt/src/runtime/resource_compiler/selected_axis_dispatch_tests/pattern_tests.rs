//! Bounded selected match patterns and priority controls.
use super::composition::{controls, input};
use super::*;
use crate::execution_control_experiment::WorkDomain;
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

#[test]
fn selected_b32_parent_attribute_wildcard_pattern() {
    let source = input("<r xmlns:p='urn:p'><n a='A' p:b='B'/><p:n a='C'/><other a='D'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:apply-templates select="@*" mode="visit"/>|<xsl:value-of select="name(.)"/>;</xsl:for-each></xsl:template><xsl:template match="n/@*" mode="visit">named:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*" mode="visit">wild:<xsl:value-of select="."/>;</xsl:template><xsl:template match="n/@*">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(
            &program,
            &source,
            "named:A;named:B;|n;wild:C;|p:n;wild:D;|other;",
        );
        let priority = style.replace(
            r#"match="@*" mode="visit""#,
            r#"match="@*" mode="visit" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "wild:A;wild:B;|n;wild:C;|p:n;wild:D;|other;",
        );
        assert!(
            execute(
                &program,
                &source,
                "active-cancel",
                &mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        for excluded in ["n/@a", "r/n/@*", "/n/@*", "n//@*", "n/@*[1]", "n/@*|text()"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("n/@*", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_named_descendant_pattern() {
    let source =
        input("<r xmlns:p='urn:p'><a><b>A</b><x><b>B</b></x></a><p:a><b>C</b></p:a><b>D</b></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let descendant = r#"<xsl:template match="a//b" mode="v">desc:<xsl:value-of select="."/>;</xsl:template>"#;
        let child = r#"<xsl:template match="a/b" mode="v">child:<xsl:value-of select="."/>;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:apply-templates select="b" mode="v"/><xsl:for-each select="x"><xsl:apply-templates select="b" mode="v"/></xsl:for-each></xsl:for-each><xsl:apply-templates select="r/b" mode="v"/></xsl:template>{descendant}{child}<xsl:template match="b" mode="v">plain:<xsl:value-of select="."/>;</xsl:template><xsl:template match="a//b">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "child:A;desc:B;plain:C;plain:D;",
        );
        let reversed = style.replace(
            &format!("{descendant}{child}"),
            &format!("{child}{descendant}"),
        );
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "desc:A;desc:B;plain:C;plain:D;",
        );
        let priority = style.replace(
            r#"match="a//b" mode="v""#,
            r#"match="a//b" mode="v" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "desc:A;desc:B;plain:C;plain:D;",
        );
        let positional = style.replace("a//b", "a//b[1]");
        if version == "1.0" {
            controls(
                &selected(&[(PRINCIPAL, &positional)]).unwrap(),
                &source,
                "child:A;desc:B;plain:C;plain:D;",
            );
        } else {
            assert_eq!(
                selected(&[(PRINCIPAL, &positional)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
        for excluded in ["/a//b", "a//b/c/d", "a//b[1][2]", "a//*", "a//b|c"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("a//b", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_three_name_patterns_respect_child_and_descendant_edges() {
    let source = input(
        "<r xmlns:p='urn:p'><a><b><c/><x><x><c/></x></x></b><x><b><c/><x><c/></x></b></x><p:b><c/></p:b></a></r>",
    );
    let sheet = |pattern: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="{pattern}">Y</xsl:template>
        <xsl:template match="c">N</xsl:template>
        </xsl:stylesheet>"#
        )
    };
    for (pattern, expected) in [
        ("a/child::b/child::c", "YNNNN"),
        ("a/b//child::c", "YYNNN"),
        ("a//child::b/c", "YNYNN"),
        ("a//b//c", "YYYYN"),
    ] {
        controls(
            &selected(&[(PRINCIPAL, &sheet(pattern))]).unwrap(),
            &source,
            expected,
        );
    }
    for pattern in [
        "a//é/c",
        "a//b/c|d",
        "a//b/c[1]",
        "a//*/c",
        "a/b//c/d",
        "/a/b//c",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(pattern))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{pattern}"
        );
    }
}

#[test]
fn selected_legacy_priorities_preserve_declaration_ties() {
    let source = input("<r><n>A</n><n>B</n></r>");
    let sheet = |version: &str, rules: &str| {
        format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="r/n"/></xsl:template>
        {rules}</xsl:stylesheet>"#
        )
    };
    let wild = r#"<xsl:template match="*" priority=".1">W</xsl:template>"#;
    let named = r#"<xsl:template match="n" priority="0.10">N</xsl:template>"#;
    let default = r#"<xsl:template match="n">D</xsl:template>"#;
    for (first, second, expected) in [
        (".5", "0.499999999999999", "WW"),
        ("1.222222222222222", "1.222222222222221", "WW"),
        ("-.24999", "-.24998", "NN"),
        ("0.1001", ".1001", "NN"),
        (".0101", "0.0101", "NN"),
        (".2511", ".25", "WW"),
        // Both spellings round to the same binary64 priority.
        ("100.000000000000001", "100.000000000000000", "NN"),
        ("1.222222222222222222", "1.222222222222222221", "NN"),
        ("0.1234567890123456", "0.1234567890123455", "WW"),
        ("0.49999999999999999", ".5", "NN"),
    ] {
        let rules = wild.replace(".1", first) + &named.replace("0.10", second);
        controls(
            &selected(&[(PRINCIPAL, &sheet("1.0", &rules))]).unwrap(),
            &source,
            expected,
        );
    }
    for priority in [
        "0.1234567890123456789",
        ".12345e2",
        "+0.00001",
        "2147483648.00001",
    ] {
        let xml = sheet("1.0", &wild.replace(".1", priority));
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for (rules, expected) in [
        (format!("{wild}{named}"), "NN"),
        (format!("{named}{wild}"), "WW"),
        (format!("{wild}{default}"), "WW"),
        (format!("{wild}{default}").replace(".1", "-0.1"), "DD"),
        (format!("{wild}{named}").replace(r#".1""#, r#".101""#), "WW"),
    ] {
        controls(
            &selected(&[(PRINCIPAL, &sheet("1.0", &rules))]).unwrap(),
            &source,
            expected,
        );
    }
    for version in ["2.0", "3.0"] {
        for priority in [
            "0.1",
            ".1",
            "0.01",
            ".01",
            ".251",
            "0.1001",
            ".0101",
            "0.0101",
            ".2511",
            ".1001",
            "-.24999",
            "0.499999999999999",
            "0.1234567890123456",
            "1.222222222222222222",
        ] {
            let xml = sheet(version, &wild.replace(".1", priority));
            assert_eq!(
                selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b32_integral_decimal_priority() {
    let source = input("<r><n>A</n><n>B</n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let named = r#"<xsl:template match="n" priority="-2.0" mode="v">named:<xsl:value-of select="."/>;</xsl:template>"#;
        let wild = r#"<xsl:template match="*" priority="-2" mode="v">wild:<xsl:value-of select="."/>;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="n" mode="v"/></xsl:for-each></xsl:template>{named}{wild}</xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "wild:A;wild:B;",
        );
        controls(
            &selected(&[(
                PRINCIPAL,
                &style.replace(&format!("{named}{wild}"), &format!("{wild}{named}")),
            )])
            .unwrap(),
            &source,
            "named:A;named:B;",
        );
        controls(
            &selected(&[(PRINCIPAL, &style.replace("-2.0", "-2."))]).unwrap(),
            &source,
            "wild:A;wild:B;",
        );
        for priority in ["-1.0", "0.000", "2147483647.00", "1.", "-1.", "2147483647."] {
            controls(
                &selected(&[(PRINCIPAL, &style.replace("-2.0", priority))]).unwrap(),
                &source,
                "named:A;named:B;",
            );
        }
        controls(
            &selected(&[(PRINCIPAL, &style.replace("-2.0", "-2147483648.00"))]).unwrap(),
            &source,
            "wild:A;wild:B;",
        );
        for priority in ["1.00000000000000001"] {
            let xml = style.replace("-2.0", priority);
            if version == "1.0" {
                for profile in [false, true] {
                    controls(
                        &compiler_program(&xml, profile),
                        &source,
                        "named:A;named:B;",
                    );
                }
            } else {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
                    FailureCategory::Unsupported
                );
            }
        }
        for excluded in [
            "1.0000000000000000000",
            "2147483648.0",
            "-2147483649.0",
            "1e0",
            "+1.0",
            ".",
            "-.",
            "+1.",
            "2147483648.",
            "1..",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("-2.0", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_child_wildcard_pattern() {
    let source = input(
        "<r xmlns:p='urn:p'><a><b><c>A</c><p:c>B</p:c></b><p:b><c>C</c></p:b></a><z><b><c>D</c></b></z></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let end = r#"<xsl:template match="a/b/*" mode="v">end:<xsl:value-of select="."/>;</xsl:template>"#;
        let middle = r#"<xsl:template match="a/*/c" mode="v">mid:<xsl:value-of select="."/>;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:for-each select="*"><xsl:apply-templates select="*" mode="v"/></xsl:for-each></xsl:for-each></xsl:template>{end}{middle}<xsl:template match="*" mode="v">plain:<xsl:value-of select="."/>;</xsl:template><xsl:template match="a/b/*">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "mid:A;end:B;mid:C;plain:D;",
        );
        let reversed = style.replace(&format!("{end}{middle}"), &format!("{middle}{end}"));
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "end:A;end:B;mid:C;plain:D;",
        );
        let priority = style.replace(
            r#"match="a/b/*" mode="v""#,
            r#"match="a/b/*" mode="v" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "end:A;end:B;mid:C;plain:D;",
        );
        let two = style.replace("a/b/*", "b/*").replace("a/*/c", "a/c");
        controls(
            &selected(&[(PRINCIPAL, &two)]).unwrap(),
            &source,
            "end:A;end:B;plain:C;end:D;",
        );
        for excluded in ["a//b/*", "a/*/*/*", "*/b", "a/b/c/*", "a/b/*[1]", "a/b/*|c"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("a/b/*", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_attribute_node_pattern() {
    let source = input("<r xmlns:p='urn:p' a='A' b='B' p:c='C'><e>D</e></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let star =
            r#"<xsl:template match="@*" mode="v">star:<xsl:value-of select="."/>;</xsl:template>"#;
        let node = r#"<xsl:template match="attribute::node()" mode="v">node:<xsl:value-of select="."/>;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="@*" mode="v"/><xsl:apply-templates select="*" mode="v"/></xsl:for-each></xsl:template>{star}{node}<xsl:template match="@b" mode="v">named;</xsl:template><xsl:template match="*" mode="v">element;</xsl:template><xsl:template match="attribute::node()">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "node:A;named;node:C;element;",
        );
        controls(
            &selected(&[(
                PRINCIPAL,
                &style.replace(&format!("{star}{node}"), &format!("{node}{star}")),
            )])
            .unwrap(),
            &source,
            "star:A;named;star:C;element;",
        );
        let priority = style.replace(
            r#"match="@*" mode="v""#,
            r#"match="@*" mode="v" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "star:A;star:B;star:C;element;",
        );
        for excluded in [
            "attribute()",
            "attribute::node()[1]",
            "attribute::node()|text()",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("attribute::node()", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_rooted_descendant_child_pattern() {
    let source = input(
        "<r xmlns:p='urn:p'><a><b>A</b><p:b>B</p:b><x><b>C</b></x></a><x><a><b>D</b></a></x><p:a><b>E</b></p:a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let rooted = r#"<xsl:template match="//a/b" mode="v">rooted:<xsl:value-of select="."/>;</xsl:template>"#;
        let relative = r#"<xsl:template match="a/b" mode="v">relative:<xsl:value-of select="."/>;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/a"><xsl:apply-templates select="*" mode="v"/><xsl:for-each select="x"><xsl:apply-templates select="b" mode="v"/></xsl:for-each></xsl:for-each><xsl:for-each select="r/x/a"><xsl:apply-templates select="b" mode="v"/></xsl:for-each><xsl:for-each select="r/*"><xsl:apply-templates select="b" mode="v"/></xsl:for-each></xsl:template>{rooted}{relative}<xsl:template match="*" mode="v">plain:<xsl:value-of select="."/>;</xsl:template><xsl:template match="//a/b">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "relative:A;plain:B;plain:C;plain:C;relative:D;relative:A;plain:E;",
        );
        let reversed = style.replace(
            &format!("{rooted}{relative}"),
            &format!("{relative}{rooted}"),
        );
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "rooted:A;plain:B;plain:C;plain:C;rooted:D;rooted:A;plain:E;",
        );
        let priority = style.replace(
            r#"match="//a/b" mode="v""#,
            r#"match="//a/b" mode="v" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "rooted:A;plain:B;plain:C;plain:C;rooted:D;rooted:A;plain:E;",
        );
        let descendant = style.replace("//a/b", "//a//b");
        if version == "1.0" {
            controls(
                &selected(&[(PRINCIPAL, &descendant)]).unwrap(),
                &source,
                "relative:A;plain:B;plain:C;rooted:C;relative:D;relative:A;plain:E;",
            );
            let higher = priority.replace("//a/b", "//a//b");
            controls(
                &selected(&[(PRINCIPAL, &higher)]).unwrap(),
                &source,
                "rooted:A;plain:B;plain:C;rooted:C;rooted:D;rooted:A;plain:E;",
            );
        } else {
            assert_eq!(
                selected(&[(PRINCIPAL, &descendant)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
        for excluded in [
            "//a/b/c",
            "//a/*",
            "//a//b[1]",
            "//a//*",
            "//a//b|c",
            "//a/b[1]",
            "//a/b|c",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("//a/b", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_qualified_modes_follow_expanded_names_through_builtin_rules() {
    let source = input("<r><n>A</n><n>B</n></r>");
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:a" xmlns:q="urn:a">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="r/n" mode="p:v"/>|<xsl:apply-templates xmlns:p="urn:b" mode="p:v"/>|<xsl:apply-templates select="r" mode="v"/></xsl:template>
        <xsl:template match="text()" mode="q:v" priority="2">A</xsl:template>
        <xsl:template match="text()" mode="p:v" priority="1">wrong</xsl:template>
        <xsl:template match="text()" xmlns:p="urn:b" mode="p:v">B</xsl:template>
        <xsl:template match="r" mode="v">plain:<xsl:apply-templates select="." mode="q:v"/></xsl:template>
        </xsl:stylesheet>"#;
    controls(
        &selected(&[(PRINCIPAL, sheet)]).unwrap(),
        &source,
        "AA|BB|plain:AA",
    );
    for guarded in [
        sheet.replace("p:v", "missing:v"),
        sheet.replace("q:v", "q:v p:v"),
        sheet.replace("q:v", "q:é"),
        sheet.replace("r/n", "/"),
        sheet.replace("r/n", "r/n/t"),
        sheet.replace("r/n", "*"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &guarded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_document_namespace_wildcards_keep_kind_and_document_order() {
    let source = input(
        "<q:r xmlns:q='urn:a' xmlns:d='urn:a' xmlns:z='urn:b' d:a='A' z:a='B' a='C'><x><q:b d:b='D'/></x><z:b/><d:c/><b/></q:r>",
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:a">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="*">
          <xsl:apply-templates select="//p:*"/>|<xsl:apply-templates select="//@p:*"/>|<xsl:apply-templates xmlns:p="urn:b" select="//@p:*"/>
        </xsl:for-each></xsl:template>
        <xsl:template match="*"><xsl:value-of select="name()"/>;</xsl:template>
        <xsl:template match="@*"><xsl:value-of select="."/>;</xsl:template>
        </xsl:stylesheet>"#;
    controls(
        &selected(&[(PRINCIPAL, sheet)]).unwrap(),
        &source,
        "q:r;q:b;d:c;|A;D;|B;",
    );
    for excluded in [
        "//absent:*",
        ".//p:*",
        "//p:*[1]",
        "//p:*|x",
        "//p:*/x",
        "//p:*\" mode=\"v",
    ] {
        let xml = sheet.replace("//p:*", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_b32_namespace_wildcard_patterns() {
    let source = input(
        "<r xmlns:q='urn:one' xmlns:d='urn:one' xmlns:z='urn:two' a='A' q:x='B' d:y='C' z:x='D'><q:n>E</q:n><d:m>F</d:m><n>G</n><z:n>H</z:n></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:one" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="@*" mode="v"/><xsl:apply-templates select="*" mode="v"/></xsl:for-each></xsl:template><xsl:template match="p:*" mode="v">ns:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@p:*" mode="v">ns:<xsl:value-of select="."/>;</xsl:template><xsl:template match="p:n" mode="v">named:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*|*" mode="v">plain:<xsl:value-of select="."/>;</xsl:template><xsl:template match="p:*">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "plain:A;ns:B;ns:C;plain:D;named:E;ns:F;plain:G;plain:H;",
        );
        controls(
            &selected(&[(PRINCIPAL, &style.replace("urn:one", "urn:two"))]).unwrap(),
            &source,
            "plain:A;plain:B;plain:C;ns:D;plain:E;plain:F;plain:G;named:H;",
        );
        let priority = style.replace(
            r#"match="@*|*" mode="v""#,
            r#"match="@*|*" mode="v" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "plain:A;plain:B;plain:C;plain:D;plain:E;plain:F;plain:G;plain:H;",
        );
        assert_eq!(
            selected(&[(PRINCIPAL, &style.replace("p:*", "absent:*"))])
                .unwrap_err()
                .category,
            FailureCategory::Invalid
        );
        for excluded in ["p:*[1]", "p:*|text()", "r/p:*", "*:n"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("p:*", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_qualified_attribute_pattern() {
    let source = input(
        "<r xmlns:q='urn:one' xmlns:d='urn:one' xmlns:z='urn:two' q:n='A' d:m='B' n='C' z:n='D'><q:n>E</q:n></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let first = r#"<xsl:template match="@p:n" mode="v">first;</xsl:template>"#;
        let second = r#"<xsl:template match="@s:n" mode="v">second;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:one" xmlns:s="urn:one" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="@*" mode="v"/><xsl:apply-templates select="*" mode="v"/></xsl:for-each></xsl:template>{first}{second}<xsl:template match="@p:*" mode="v">ns:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*|*" mode="v">plain:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@p:n">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "second;ns:B;plain:C;plain:D;plain:E;",
        );
        let reversed = style.replace(&format!("{first}{second}"), &format!("{second}{first}"));
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "first;ns:B;plain:C;plain:D;plain:E;",
        );
        let priority = style.replace(
            r#"match="@p:n" mode="v""#,
            r#"match="@p:n" mode="v" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "first;ns:B;plain:C;plain:D;plain:E;",
        );
        controls(
            &selected(&[(PRINCIPAL, &style.replace("urn:one", "urn:two"))]).unwrap(),
            &source,
            "plain:A;plain:B;plain:C;second;plain:E;",
        );
        assert_eq!(
            selected(&[(PRINCIPAL, &style.replace("@p:n", "@absent:n"))])
                .unwrap_err()
                .category,
            FailureCategory::Invalid
        );
        for excluded in ["@p:n[1]", "@p:n|text()", "r/@p:n", "attribute::p:n"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("@p:n", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_two_wildcard_child_pattern() {
    let source = input(
        "<r xmlns:p='urn:p'><a><b><c>A</c><p:c>B</p:c></b><p:b><c>C</c></p:b></a><p:a><b><c>D</c></b></p:a><z><a><b>E</b></a></z></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let two = r#"<xsl:template match="a/*/*" mode="v">two:<xsl:value-of select="."/>;</xsl:template>"#;
        let one = r#"<xsl:template match="a/b/*" mode="v">one:<xsl:value-of select="."/>;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:for-each select="*"><xsl:apply-templates select="*" mode="v"/></xsl:for-each></xsl:for-each></xsl:template>{two}{one}<xsl:template match="*" mode="v">plain:<xsl:value-of select="."/>;</xsl:template><xsl:template match="a/*/*">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "one:A;one:B;two:C;plain:D;plain:E;",
        );
        let reversed = style.replace(&format!("{two}{one}"), &format!("{one}{two}"));
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "two:A;two:B;two:C;plain:D;plain:E;",
        );
        let priority = style.replace(
            r#"match="a/*/*" mode="v""#,
            r#"match="a/*/*" mode="v" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "two:A;two:B;two:C;plain:D;plain:E;",
        );
        for excluded in ["a/*/*/*", "*/*/*", "a//*/*", "a/*/*[1]", "a/*/*|b"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("a/*/*", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_wildcard_attribute_presence() {
    let source = input(
        "<r xmlns:p='urn:p'><n flag=''>A</n><n flag='false'>B</n><n>C</n><p:n flag=''>D</p:n><n p:flag=''>E</n><n flag='x' other=''>F</n></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let flag = r#"<xsl:template match="*[@flag]" mode="v">flag:<xsl:value-of select="."/>;</xsl:template>"#;
        let other = r#"<xsl:template match="*[@other]" mode="v">other:<xsl:value-of select="."/>;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/*" mode="v"/></xsl:template>{flag}{other}<xsl:template match="n" mode="v">named:<xsl:value-of select="."/>;</xsl:template><xsl:template match="*" mode="v">plain;</xsl:template><xsl:template match="*[@flag]">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "flag:A;flag:B;named:C;flag:D;named:E;other:F;",
        );
        let reversed = style.replace(&format!("{flag}{other}"), &format!("{other}{flag}"));
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "flag:A;flag:B;named:C;flag:D;named:E;flag:F;",
        );
        let priority = style.replace(
            r#"match="*[@flag]" mode="v""#,
            r#"match="*[@flag]" mode="v" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "flag:A;flag:B;named:C;flag:D;named:E;flag:F;",
        );
        let node_test = style.replace("*[@flag]", "node()[@flag]");
        if version == "1.0" {
            controls(
                &selected(&[(PRINCIPAL, &node_test)]).unwrap(),
                &source,
                "flag:A;flag:B;named:C;flag:D;named:E;other:F;",
            );
        } else {
            assert_eq!(
                selected(&[(PRINCIPAL, &node_test)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
        for excluded in [
            "node()[@flag]|n",
            "node()[@p:flag]",
            "node()[@flag][1]",
            "*[@p:flag]",
            "*[@flag=+0]",
            "*[@flag][1]",
            "*[@flag]|n",
            "r/*[@flag]",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("*[@flag]", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_exact_quarter_priority() {
    let source = input("<r><n>A</n><n>B</n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let named = r#"<xsl:template match="n" mode="v">named;</xsl:template>"#;
        let quarter = r#"<xsl:template match="*" mode="v" priority="0.25">quarter;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/n" mode="v"/></xsl:template>{quarter}{named}<xsl:template match="*" priority="2.75">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        for priority in ["0.25", "0.2500", "0.5", "0.75", "2147483647.75"] {
            controls(
                &selected(&[(PRINCIPAL, &style.replace("0.25", priority))]).unwrap(),
                &source,
                "quarter;quarter;",
            );
        }
        for priority in ["-0.25", "-0.5", "-0.75", "-2147483648.75"] {
            controls(
                &selected(&[(PRINCIPAL, &style.replace("0.25", priority))]).unwrap(),
                &source,
                "named;named;",
            );
        }
        let tie = style.replace(
            r#"match="n" mode="v""#,
            r#"match="n" mode="v" priority="0.250""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &tie)]).unwrap(),
            &source,
            "named;named;",
        );
        let tie_named = named.replace(r#"mode="v""#, r#"mode="v" priority="0.250""#);
        let reversed = tie.replace(
            &format!("{quarter}{tie_named}"),
            &format!("{tie_named}{quarter}"),
        );
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "quarter;quarter;",
        );
        for priority in ["0.25000000000000001", "0.49999999999999999"] {
            let xml = style.replace("0.25", priority);
            if version == "1.0" {
                for profile in [false, true] {
                    controls(
                        &compiler_program(&xml, profile),
                        &source,
                        "quarter;quarter;",
                    );
                }
            } else {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
                    FailureCategory::Unsupported
                );
            }
        }
        for excluded in [
            "2147483648.25",
            "-2147483649.25",
            "+1.25",
            "2.5e-1",
            "0.2500000000000000000",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("0.25", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_wildcard_attribute_literal() {
    let source = input(
        "<r xmlns:p='urn:p'><n flag='false' other='false'>A</n><n flag='true'>B</n><n flag='false '>C</n><n flag=''>D</n><n>E</n><n p:flag='false'>F</n><p:n flag='false'>G</p:n></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let flag = r#"<xsl:template match="*[@flag='false']" mode="v">flag:<xsl:value-of select="."/>;</xsl:template>"#;
        let other = r#"<xsl:template match="*[@other='false']" mode="v">other:<xsl:value-of select="."/>;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/*" mode="v"/></xsl:template>{flag}{other}<xsl:template match="n" mode="v">named:<xsl:value-of select="."/>;</xsl:template><xsl:template match="*" mode="v">plain:<xsl:value-of select="."/>;</xsl:template><xsl:template match="*[@flag='false']">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "other:A;named:B;named:C;named:D;named:E;named:F;flag:G;",
        );
        controls(
            &selected(&[(PRINCIPAL, &style.replace("'false'", "&quot;false&quot;"))]).unwrap(),
            &source,
            "other:A;named:B;named:C;named:D;named:E;named:F;flag:G;",
        );
        let reversed = style.replace(&format!("{flag}{other}"), &format!("{other}{flag}"));
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "flag:A;named:B;named:C;named:D;named:E;named:F;flag:G;",
        );
        let priority = style.replace(
            r#"match="*[@flag='false']" mode="v""#,
            r#"match="*[@flag='false']" mode="v" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "flag:A;named:B;named:C;named:D;named:E;named:F;flag:G;",
        );
        let empty = style.replace("*[@flag='false']", "*[@flag='']");
        controls(
            &selected(&[(PRINCIPAL, &empty)]).unwrap(),
            &source,
            "other:A;named:B;named:C;flag:D;named:E;named:F;plain:G;",
        );
        for excluded in [
            "*[@flag=+0]",
            "*[@p:flag='false']",
            "*[@flag='false'][1]",
            "*[@flag='false']|n",
            "r/*[@flag='false']",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("*[@flag='false']", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_omitted_zero_priority() {
    let source = input("<r><n>A</n><n>B</n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let wildcard = r#"<xsl:template match="*" mode="v" priority=".5">wild;</xsl:template>"#;
        let named = r#"<xsl:template match="n" mode="v" priority="0.5">named;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/n" mode="v"/></xsl:template>{wildcard}{named}<xsl:template match="*" priority=".75">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            "named;named;",
        );
        let reversed = style.replace(&format!("{wildcard}{named}"), &format!("{named}{wildcard}"));
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "wild;wild;",
        );
        let zero = style.replace("0.5", "0");
        for value in [".25", ".5", ".7500"] {
            controls(
                &selected(&[(
                    PRINCIPAL,
                    &zero.replace(r#"priority=".5""#, &format!("priority=\"{value}\"")),
                )])
                .unwrap(),
                &source,
                "wild;wild;",
            );
        }
        for value in [".0", "-.0", "-.25", "-.5", "-.750"] {
            controls(
                &selected(&[(
                    PRINCIPAL,
                    &zero.replace(r#"priority=".5""#, &format!("priority=\"{value}\"")),
                )])
                .unwrap(),
                &source,
                "named;named;",
            );
        }
        let rounded = zero.replace(r#"priority=".5""#, r#"priority=".50000000000000001""#);
        if version == "1.0" {
            for profile in [false, true] {
                controls(&compiler_program(&rounded, profile), &source, "wild;wild;");
            }
        } else {
            assert_eq!(
                selected(&[(PRINCIPAL, &rounded)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
        for excluded in ["+.5", ".5e0", ".5000000000000000000"] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &zero.replace(r#"priority=".5""#, &format!("priority=\"{excluded}\""))
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
        for invalid in [".", "-."] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &zero.replace(r#"priority=".5""#, &format!("priority=\"{invalid}\""))
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported,
                "{invalid}"
            );
        }
    }
}

#[test]
fn selected_b32_text_comment_literal() {
    let source = input("<r>hit<!--hit-->miss<!-- hit --><?p hit?><n>hit</n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let text = r#"<xsl:template match="text()[.='hit']" mode="v">T;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="node()" mode="v"/><xsl:for-each select="n"><xsl:apply-templates select="text()" mode="v"/></xsl:for-each></xsl:for-each></xsl:template>{text}<xsl:template match="comment()[.='hit']" mode="v">C;</xsl:template><xsl:template match="text()" mode="v">t;</xsl:template><xsl:template match="comment()" mode="v">c;</xsl:template><xsl:template match="processing-instruction()" mode="v">pi;</xsl:template><xsl:template match="*" mode="v">e;</xsl:template><xsl:template match="text()[.='hit']">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "T;C;t;c;pi;e;T;");
        controls(
            &selected(&[(PRINCIPAL, &style.replace("'hit'", "&quot;hit&quot;"))]).unwrap(),
            &source,
            "T;C;t;c;pi;e;T;",
        );
        controls(
            &selected(&[(
                PRINCIPAL,
                &style.replace("comment()[.='hit']", "comment()[.=' hit ']"),
            )])
            .unwrap(),
            &source,
            "T;c;t;C;pi;e;T;",
        );
        let twin = text.replace(">T;", ">Q;");
        let later = style.replace(text, &format!("{text}{twin}"));
        controls(
            &selected(&[(PRINCIPAL, &later)]).unwrap(),
            &source,
            "Q;C;t;c;pi;e;Q;",
        );
        let priority = later.replace(
            text,
            &text.replace(r#"mode="v""#, r#"mode="v" priority="1""#),
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "T;C;t;c;pi;e;T;",
        );
        assert!(
            execute(
                &compiled,
                &source,
                "active-cancel",
                &mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XPathOperation, 1)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        controls(&compiled, &source, "T;C;t;c;pi;e;T;");
        let element = style.replace("text()[.='hit']", "n[.='hit']");
        controls(
            &selected(&[(PRINCIPAL, &element)]).unwrap(),
            &source,
            "t;C;t;c;pi;T;t;",
        );
        for excluded in [
            "text()[.!='hit']",
            "text()[contains(.,'hit')]",
            "text()[.='hit'][1]",
            "text()[.='hit']|comment()",
            "n[contains(.,'hit')]",
            "processing-instruction()[contains(.,'hit')]",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("text()[.='hit']", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_pi_matches() {
    let source = input("<r><?p hit?><?p miss?><?q hit?><?P hit?><!--hit-->hit<n/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let content =
            r#"<xsl:template match="processing-instruction()[.='hit']" mode="v">V;</xsl:template>"#;
        let both = r#"<xsl:template match="processing-instruction('p')[.='hit']" mode="v">B;</xsl:template>"#;
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="node()" mode="v"/></xsl:for-each></xsl:template>{content}{both}<xsl:template match="processing-instruction('p')" mode="v">N;</xsl:template><xsl:template match="processing-instruction()" mode="v">G;</xsl:template><xsl:template match="comment()" mode="v">C;</xsl:template><xsl:template match="text()" mode="v">T;</xsl:template><xsl:template match="*" mode="v">E;</xsl:template><xsl:template match="processing-instruction('p')[.='hit']">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "B;N;V;V;C;T;E;");
        controls(
            &selected(&[(
                PRINCIPAL,
                &style
                    .replace("'p'", "&quot;p&quot;")
                    .replace("'hit'", "&quot;hit&quot;"),
            )])
            .unwrap(),
            &source,
            "B;N;V;V;C;T;E;",
        );
        let reversed = style.replace(&format!("{content}{both}"), &format!("{both}{content}"));
        controls(
            &selected(&[(PRINCIPAL, &reversed)]).unwrap(),
            &source,
            "V;N;V;V;C;T;E;",
        );
        let priority = reversed.replace(
            both,
            &both.replace(r#"mode="v""#, r#"mode="v" priority="1""#),
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "B;N;V;V;C;T;E;",
        );
        assert!(
            execute(
                &compiled,
                &source,
                "active-cancel",
                &mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XPathOperation, 1)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        controls(&compiled, &source, "B;N;V;V;C;T;E;");
        for excluded in [
            "processing-instruction('*')",
            "processing-instruction('p')[contains(.,'hit')]",
            "processing-instruction('p')[.='hit'][1]",
            "processing-instruction('p')|text()",
            "r/processing-instruction('p')",
        ] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("processing-instruction('p')[.='hit']", excluded)
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_explicit_relative_pi_dispatch() {
    let source = input(
        "<?p root?><r><?p first?><?P upper?><?q other?><?p last?><!--p-->p<n><?p nested?></n></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="./processing-instruction('p')" mode="v"/>|<xsl:for-each select="r"><xsl:apply-templates select="./processing-instruction('p')" mode="v"/>|<xsl:apply-templates select="./processing-instruction('*')" mode="v"/>|<xsl:apply-templates select="./processing-instruction('missing')" mode="v"/></xsl:for-each></xsl:template><xsl:template match="processing-instruction()" mode="v"><xsl:value-of select="."/>;</xsl:template><xsl:template match="processing-instruction()">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "root;|first;last;||");
        controls(
            &selected(&[(PRINCIPAL, &style.replace("'p'", "&quot;p&quot;"))]).unwrap(),
            &source,
            "root;|first;last;||",
        );
        controls(
            &selected(&[(PRINCIPAL, &style.replace("'p'", "'P'"))]).unwrap(),
            &source,
            "|upper;||",
        );
        assert!(
            execute(
                &compiled,
                &source,
                "active-cancel",
                &mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        controls(&compiled, &source, "root;|first;last;||");
        for excluded in [
            "./processing-instruction('p')[1]",
            "./processing-instruction('p')|text()",
            "r/processing-instruction('p')",
            "processing-instruction('p')",
        ] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("./processing-instruction('p')", excluded)
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b35_wildcard_attribute_numeric_equality() {
    let source = input(
        r#"<r xmlns:p="urn:p"><n flag="&#9;004.0 ">A</n><p:n flag="4">B</p:n><n p:flag="4">C</n><n flag="4&#160;">D</n><n flag="4e0">E</n><n flag="+4">F</n><n flag="-0">G</n><n flag="">H</n></r>"#,
    );
    for version in ["1.0", "2.0", "3.0"] {
        let compile = |pattern: &str| {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="{pattern}"><xsl:value-of select="."/></xsl:template><xsl:template match="text()"/></xsl:stylesheet>"#
            );
            selected(&[(PRINCIPAL, &sheet)])
        };
        for (pattern, expected) in [("*[@flag=4]", "AB"), ("*[@flag=0]", "G")] {
            controls(&compile(pattern).unwrap(), &source, expected);
        }
        for pattern in ["*[@flag=-1]", "*[@flag=4]|n", "*[@flag=4 and @x=1]"] {
            assert_eq!(
                compile(pattern).unwrap_err().category,
                FailureCategory::Unsupported,
                "{pattern}"
            );
        }
    }
}

#[test]
fn selected_static_true_descendant_preserves_pattern_priority() {
    let source = input("<r xmlns:p='urn:p'><v>A</v><x><v>B</v></x><p:v>C</p:v></r>");
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="//v[true()]">T<xsl:value-of select="."/></xsl:template>
    <xsl:template match="v">N</xsl:template>
    </xsl:stylesheet>"#;
    let program = selected(&[(PRINCIPAL, style)]).unwrap();
    controls(&program, &source, "TATBC");
    controls(&program, &input("<v>root</v>"), "Troot");
    let priority = style.replace(r#"match="v""#, r#"match="v" priority="1""#);
    controls(
        &selected(&[(PRINCIPAL, &priority)]).unwrap(),
        &source,
        "NNC",
    );
    for excluded in [
        "//v[false()]",
        "//v[true()]|x",
        "//*[true()]",
        "//v/x[true()]",
        "//v[true()][1]",
    ] {
        let other = style.replace("//v[true()]", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_attribute_name_predicate_wins_over_bare_attribute() {
    let source = input("<r xmlns:p='urn:p'><n x='A'/><n p:x='B'/><n y='C'/></r>");
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="n"><xsl:apply-templates select="@*" mode="v"/></xsl:template>
    <xsl:template match="@*[name()='x']" mode="v">P</xsl:template>
    <xsl:template match="@x" mode="v">N</xsl:template>
    <xsl:template match="@*" mode="v">A</xsl:template>
    <xsl:template match="@*">wrong</xsl:template></xsl:stylesheet>"#;
    for predicate in ["name()='x'", "name(.) = &quot;x&quot;"] {
        let style = sheet.replace("name()='x'", predicate);
        controls(&selected(&[(PRINCIPAL, &style)]).unwrap(), &source, "PAA");
        let priority = style.replace(r#"match="@x""#, r#"match="@x" priority="1""#);
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "NAA",
        );
    }
    let variable = sheet.replace("@*[name()='x']", "@*[name()=$x]");
    assert_eq!(
        selected(&[(PRINCIPAL, &variable)]).unwrap_err().category,
        FailureCategory::Invalid
    );
    for excluded in ["@*[name()='p:x']", "@*[name()='x']|@y", "@*[name()='x'][1]"] {
        let style = sheet.replace("@*[name()='x']", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_node_attribute_presence_excludes_non_elements() {
    let source = input("<r>text<!--comment--><?pi value?><n flag=''/><n/></r>");
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="r"><xsl:apply-templates/></xsl:template>
    <xsl:template match="node()[@flag]">P</xsl:template>
    <xsl:template match="n">N</xsl:template>
    <xsl:template match="node()">A</xsl:template></xsl:stylesheet>"#;
    controls(&selected(&[(PRINCIPAL, style)]).unwrap(), &source, "AAAPN");
    let priority = style.replace(r#"match="n""#, r#"match="n" priority="1""#);
    controls(
        &selected(&[(PRINCIPAL, &priority)]).unwrap(),
        &source,
        "AAANN",
    );
}

#[test]
fn selected_rooted_position_counts_named_children_per_parent() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="//v[2]">T<xsl:value-of select="."/></xsl:template>
    <xsl:template match="v">N</xsl:template>
    </xsl:stylesheet>"#;
    let source = input(
        "<r xmlns:p='urn:p'><v>A</v><p:v>P</p:v><v>B</v><x><v>C</v><y/><v>D</v></x><v>E</v></r>",
    );
    let program = selected(&[(PRINCIPAL, style)]).unwrap();
    controls(&program, &source, "NPTBNTDN");
    controls(&program, &input("<v>root</v>"), "N");
    let first = style.replace("[2]", "[1]");
    controls(
        &selected(&[(PRINCIPAL, &first)]).unwrap(),
        &source,
        "TAPNTCNN",
    );
    let priority = style.replace(r#"match="v""#, r#"match="v" priority="1""#);
    controls(
        &selected(&[(PRINCIPAL, &priority)]).unwrap(),
        &source,
        "NPNNNN",
    );
    for excluded in [
        "//v[2]|x",
        "//v[2][1]",
        "//v/x[2]",
        "//v[@id]",
        "//*[2]",
        "//v[4294967296]",
    ] {
        let other = style.replace("//v[2]", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_descendant_positions_count_each_parents_named_children() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="a//b[2]">T<xsl:value-of select="."/></xsl:template>
    <xsl:template match="a//b[position() != 2]">O<xsl:value-of select="."/></xsl:template>
    <xsl:template match="b">N</xsl:template>
    </xsl:stylesheet>"#;
    let source = input(
        "<r xmlns:p='urn:p'><a><b>A</b><p:b>P</p:b><b>B</b><x><b>C</b><y/><b>D</b></x><b>E</b></a><b>F</b><p:a><b>G</b></p:a></r>",
    );
    controls(
        &selected(&[(PRINCIPAL, style)]).unwrap(),
        &source,
        "OAPTBOCTDOENN",
    );
    let priority = style.replace(r#"match="b""#, r#"match="b" priority="1""#);
    controls(
        &selected(&[(PRINCIPAL, &priority)]).unwrap(),
        &source,
        "NPNNNNNN",
    );
    for pattern in [
        "a//b[+2]",
        "a//b[position() != +2]",
        "a//b[2]|x",
        "a//b[4294967296]",
        "//a//b[position()!=2]",
        "a//b[position()!=2]|q",
    ] {
        let other = style.replace("a//b[2]", pattern);
        assert!(selected(&[(PRINCIPAL, &other)]).is_err(), "{pattern}");
    }
}

#[test]
fn relative_descendant_wildcard_allows_zero_or_many_intervening_elements() {
    let source = input(
        "<doc xmlns:p='urn:p'><r>text<!--skip--><?pi ok?><p:a/><b><c><d/></c></b></r><p:r><other/></p:r></doc>",
    );
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="//node()"/></xsl:template>
        <xsl:template match="r//*"><xsl:value-of select="local-name()"/>;</xsl:template>
        <xsl:template match="node()">-</xsl:template>
    </xsl:stylesheet>"#;
    controls(&compiler_program(xml, false), &source, "-----a;b;c;d;--");
}

#[test]
fn named_modes_separate_rooted_and_relative_wildcard_patterns() {
    let source = input("<r><r><x/></r><y/></r>");
    let relative = r#"<xsl:template match="r//*" mode="d">R</xsl:template>"#;
    let rooted = r#"<xsl:template match="/r//*" mode="d">D</xsl:template>"#;
    let style = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="//*" mode="d"/>|<xsl:apply-templates select="//*" mode="c"/></xsl:template>
        {relative}{rooted}
        <xsl:template match="r/*" mode="c">R</xsl:template>
        <xsl:template match="/r/*" mode="c">C</xsl:template>
        <xsl:template match="*" mode="c">F</xsl:template>
        <xsl:template match="*" mode="d">F</xsl:template>
    </xsl:stylesheet>"#
    );
    let reversed = style.replace(
        &format!("{relative}{rooted}"),
        &format!("{rooted}{relative}"),
    );
    for (xml, expected) in [(&style, "FDDD|FCRC"), (&reversed, "FRRR|FCRC")] {
        controls(&compiler_program(xml, false), &source, expected);
        controls(&selected(&[(PRINCIPAL, xml)]).unwrap(), &source, expected);
    }
    for rule in [
        r#"match="r//*""#,
        r#"match="r//*" mode="d" priority="1""#,
        r#"match="r//*|y" mode="d""#,
    ] {
        let rejected = style.replace(r#"match="r//*" mode="d""#, rule);
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn legacy_large_integer_priorities_use_shared_binary64_order() {
    let source = input("<r><n>A</n><n>B</n></r>");
    let style = |first: &str, second: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output method="text"/>
<xsl:template match="/"><xsl:apply-templates select="r/n"/></xsl:template>
<xsl:template match="*" priority="{first}">W</xsl:template>
<xsl:template match="n" priority="{second}">N</xsl:template>
</xsl:stylesheet>"#
        )
    };
    for (first, second, expected) in [
        ("9007199254740993", "9007199254740992", "NN"),
        ("9007199254740994", "9007199254740992", "WW"),
        ("99999999999999999999999999999999999999", "2147483648", "WW"),
        ("-2147483649", "-99999999999999999", "WW"),
    ] {
        for profile in [false, true] {
            controls(
                &compiler_program(&style(first, second), profile),
                &source,
                expected,
            );
        }
    }
    let builtin = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output method="text"/>
<xsl:template match="/"><xsl:apply-templates select="r/n"/></xsl:template>
<xsl:template match="text()" priority="-99999999999999999">T</xsl:template></xsl:stylesheet>"#;
    for profile in [false, true] {
        controls(&compiler_program(builtin, profile), &source, "TT");
    }
    for bad in [
        style("100000000000000000000000000000000000000", "0"),
        style("+2147483648", "0"),
        style("2147483648.0", "0"),
        style("1e12", "0"),
        style("9007199254740993", "0").replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn explicit_descendant_wildcard_priority_competes_only_for_elements() {
    let source = input("<r xmlns:p='urn:p'>A<p:n>B</p:n><n>C</n><!--skip--><?pi skip?></r>");
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="//*" priority="-100">[<xsl:apply-templates select="node()"/>]</xsl:template>
<xsl:template match="n" priority="-99">N</xsl:template>
</xsl:stylesheet>"#;
    for profile in [false, true] {
        controls(&compiler_program(style, profile), &source, "[A[B]N]");
        controls(
            &compiler_program(&style.replace("-100", "1"), profile),
            &source,
            "[A[B][C]]",
        );
    }
    for bad in [
        style.replace(" priority=\"-100\"", ""),
        style.replace("//*", "//*|n"),
        style.replace("//*", "//*[1]"),
        style.replace("priority=\"-100\"", "priority=\"-100\" mode=\"m\""),
        style.replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn qualified_document_child_matches_expanded_name_at_root_only() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:outer">
<xsl:output method="text"/>
<xsl:template match="/"><xsl:apply-templates select="*"/></xsl:template>
<xsl:template match="/p:a" xmlns:p="urn:inner">A</xsl:template>
<xsl:template match="*">[<xsl:apply-templates select="*"/>]</xsl:template>
</xsl:stylesheet>"#;
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        for (xml, expected) in [
            ("<q:a xmlns:q='urn:inner'/>", "A"),
            ("<a xmlns='urn:inner'/>", "A"),
            ("<p:a xmlns:p='urn:outer'/>", "[]"),
            ("<a/>", "[]"),
            ("<doc><a xmlns='urn:inner'/></doc>", "[[]]"),
        ] {
            controls(&program, &input(xml), expected);
        }
    }
    for bad in [
        sheet.replace("/p:a", "/p:a/b"),
        sheet.replace("/p:a", "/p:a|b"),
        sheet.replace("match=\"/p:a\"", "match=\"/p:a\" priority=\"1\""),
        sheet.replace("1.0", "2.0"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn qualified_element_unions_use_each_arms_priority() {
    let source = input(
        "<r xmlns:q='urn:p' xmlns:z='urn:z'><n>A</n><q:n>B</q:n><q:m>C</q:m><z:n>D</z:n></r>",
    );
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="1.0">
<xsl:output method="text"/>
<xsl:template match="/"><xsl:apply-templates select="r/*" mode="v"/></xsl:template>
<xsl:template match="n | p:n | * | p:*" mode="v">N<xsl:value-of select="."/></xsl:template>
<xsl:template match="n | p:n | * | p:*" mode="v" priority="-.1">W<xsl:value-of select="."/></xsl:template>
<xsl:template match="n | p:n">wrong</xsl:template>
</xsl:stylesheet>"#;
    for (priority, expected) in [("-.1", "NANBWCWD"), ("-.4", "NANBNCWD"), ("1", "WAWBWCWD")] {
        controls(
            &selected(&[(PRINCIPAL, &sheet.replace("-.1", priority))]).unwrap(),
            &source,
            expected,
        );
    }
    assert_eq!(
        selected(&[(PRINCIPAL, &sheet.replace("p:n", "absent:n"))])
            .unwrap_err()
            .category,
        FailureCategory::Invalid
    );
    for bad in [
        "p:n|@p:*",
        "p:*|text()",
        "p:n|a/b",
        "p:n|n[1]",
        "p:n|a|b|c|d",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet.replace("n | p:n | * | p:*", bad))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
    assert_eq!(
        selected(&[(PRINCIPAL, &sheet.replace("1.0", "2.0").replace("-.1", "1"))])
            .unwrap_err()
            .category,
        FailureCategory::Unsupported
    );
}

#[test]
fn indexed_middle_child_and_final_last_keep_separate_focus() {
    let source =
        input("<r><g><i>A</i></g><other/><g><i>B</i><i>C</i><other/></g><g><i>D</i></g></r>");
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="/"><xsl:apply-templates select="r/g[2]/i[last()]"/></xsl:template>
<xsl:template match="r/g[((2*4) div 4)]/i[last()]">hit:<xsl:value-of select="."/></xsl:template>
<xsl:template match="i">miss</xsl:template>
</xsl:stylesheet>"#;
    for (index, expected) in [("2", "hit:C"), ("1", "miss"), ("4", "")] {
        let style = sheet.replace("g[2]", &format!("g[{index}]"));
        for profile in [false, true] {
            controls(&compiler_program(&style, profile), &source, expected);
        }
    }
    for path in [
        "r/g[2]/i[1]",
        "r/g[2]/i[last()]|i",
        "r/*[2]/i[last()]",
        "r/g[2][1]/i[last()]",
    ] {
        let style = sheet.replace("r/g[((2*4) div 4)]/i[last()]", path);
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
    for style in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("g[2]", "g[1+1]"),
        sheet.replace("g[2]", "g[0]"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn wildcard_presence_uses_attribute_namespace_independently_of_element() {
    let source = input(
        r#"<r xmlns:q="urn:p" xmlns:z="urn:z"><n xmlns="urn:p" up="1">A</n><n xmlns="urn:p" q:up="">B</n><n z:up="1">C</n><n q:up="1">D</n></r>"#,
    );
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p">
<xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/*"/></xsl:template>
<xsl:template match="*[@up]">plain:<xsl:value-of select="."/>;</xsl:template>
<xsl:template match="*[@p:up]">bound:<xsl:value-of select="."/>;</xsl:template>
<xsl:template match="*">other:<xsl:value-of select="."/>;</xsl:template>
</xsl:stylesheet>"#;
    for profile in [false, true] {
        controls(
            &compiler_program(sheet, profile),
            &source,
            "plain:A;bound:B;other:C;bound:D;",
        );
        controls(
            &compiler_program(&sheet.replace("urn:p", "urn:z"), profile),
            &source,
            "plain:A;other:B;bound:C;other:D;",
        );
    }
    let error = selected(&[(PRINCIPAL, &sheet.replace("@p:", "@absent:"))]).unwrap_err();
    assert_eq!(error.category, FailureCategory::Invalid);
    assert_eq!(error.code, "FXST0031");
    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    for bad in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("*[@p:up]", "*[@p:up]|n"),
        sheet.replace("*[@p:up]", "*[@p:up][1]"),
        sheet.replace("*[@p:up]", "node()[@p:up]"),
        sheet.replace("*[@p:up]", "*[@p:up]\" priority=\"1"),
        sheet.replace("*[@p:up]", "*[@p:up]\" mode=\"m"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn rooted_named_attribute_equality_matches_string_values_at_each_depth() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
<xsl:output method="text"/>
<xsl:template match="//v[@id='36']">T<xsl:value-of select="."/></xsl:template>
<xsl:template match="v">N</xsl:template></xsl:stylesheet>"#;
    let source = input(
        "<r xmlns:p='urn:p'><v id='36'>A</v><v id='036'/><g><v p:id='36'/><v/><v id='36'>B</v><v id=''/></g></r>",
    );
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        controls(&program, &source, "TANNNTBN");
        controls(&program, &input("<v id='36'>R</v>"), "TR");
        controls(
            &compiler_program(&sheet.replace("'36'", "&quot;36&quot;"), profile),
            &source,
            "TANNNTBN",
        );
        controls(
            &compiler_program(&sheet.replace("'36'", "''"), profile),
            &source,
            "NNNNNT",
        );
    }
    for bad in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("//v[", "//*["),
        sheet.replace("36']", "36'][1]"),
        sheet.replace("36']", "36']|a"),
        sheet.replace("36']", "36']\" mode=\"m"),
        sheet.replace("36']", "36']\" priority=\"1"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn position_pattern_pair_counts_per_parent_and_dispatches_overlap_once() {
    let source = input(
        "<r xmlns:p='urn:p'><v>A</v><g><v>B</v><p:v>P</p:v><x/><v>C</v><v>D</v></g><h><v>E</v><v>F</v></h></r>",
    );
    let base = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/>
    <xsl:template match="//v[1] | g/v[2]">T<xsl:value-of select="."/></xsl:template>
    <xsl:template match="v">N</xsl:template>
    </xsl:stylesheet>"#;
    for (pair, expected) in [
        ("//v[1] | g/v[2]", "TATBPTCNTEN"),
        ("g/v[2]|//v[1]", "TATBPTCNTEN"),
        ("//v[1]|g/v[1]", "TATBPNNTEN"),
    ] {
        let style = base.replace("//v[1] | g/v[2]", pair);
        for profile in [true, false] {
            controls(&compiler_program(&style, profile), &source, expected);
        }
    }
    let priority = base.replace(r#"match="v""#, r#"match="v" priority="1""#);
    controls(
        &selected(&[(PRINCIPAL, &priority)]).unwrap(),
        &source,
        "NNPNNNN",
    );
    for excluded in [
        "//v[1]|語/v[2]",
        "//v[1]|g/w[2]",
        "//v[1]|g/v[0]",
        "//v[1]|g/v[last()]",
        "//v[1]|g/v[2]|v",
        "//v[1]|g//v[2]",
        "//v[1]|g/v[2][1]",
    ] {
        let other = base.replace("//v[1] | g/v[2]", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
    for other in [
        base.replace("1.0", "2.0"),
        base.replace(
            "<xsl:template match=\"//",
            "<xsl:template priority=\"2\" match=\"//",
        ),
        base.replace(
            "<xsl:template match=\"//",
            "<xsl:template mode=\"m\" match=\"//",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn indexed_attribute_match_counts_named_siblings_within_each_parent() {
    let source = input(
        "<r><g><b><c n='A'/></b></g><x/><g><b><c n='B'/></b><x/><b><c n='C'/><c n='D'/></b></g><group><g/><g><b/><b><c n='E'/></b></g></group></r>",
    );
    let pattern = "g[2]/b[position()=2]/c/@n";
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="g[2]/b[position()=2]/c/@n"><xsl:value-of select="."/></xsl:template>
        <xsl:template match="b/c"><xsl:apply-templates select="@n"/></xsl:template>
        <xsl:template match="@n" priority="-1">-</xsl:template>
    </xsl:stylesheet>"#;
    for profile in [true, false] {
        controls(&compiler_program(style, profile), &source, "--CDE");
    }
    for other in [
        "g[0]/b[position()=2]/c/@n",
        "g[1]/b[position()=0]/c/@n",
        "g[1]/b[position()=2]/*/@n",
        "g[1]/b[position()=2]/c/@*",
        "g[1]/b[position()=2]/語/@n",
        "g[1]/b[position()=2]/c/@n|@n",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &style.replace(pattern, other))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
    for other in [
        style.replace("1.0", "2.0"),
        style.replace(pattern, &format!(r#"{pattern}" priority="1"#)),
        style.replace(pattern, &format!(r#"{pattern}" mode="m"#)),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn nested_existence_matches_only_the_filtered_child_path() {
    let source = input(
        "<r xmlns:p='urn:p'><v><a><b/><b><c/></b></a></v><v><a><b/><c/></a></v><v><b><c/></b></v><v><a><b><p:c/></b></a></v></r>",
    );
    let pattern = "v[(a/b)[c]]";
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="v[(a/b)[c]]">T</xsl:template>
        <xsl:template match="v">N</xsl:template>
    </xsl:stylesheet>"#;
    for profile in [true, false] {
        controls(&compiler_program(style, profile), &source, "TNNN");
    }
    for other in [
        style.replace("1.0", "2.0"),
        style.replace(pattern, r#"v[(a/b)[c]]" priority="2"#),
        style.replace(pattern, r#"v[(a/b)[c]]" mode="m"#),
        style.replace(pattern, "v[(a/b)[@c]]"),
        style.replace(pattern, "v[(a/b)[c/d]]"),
        style.replace(pattern, "v[(a/b)[c]]|n"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}
