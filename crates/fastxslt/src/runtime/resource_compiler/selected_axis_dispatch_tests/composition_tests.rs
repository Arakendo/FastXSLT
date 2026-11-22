//! Bounded composed-axis dispatch admission and shared navigation controls.
use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

fn input(xml: &str) -> Document {
    Document::from_parsed(
        parse_document(
            "urn:axis-composition",
            xml.as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

fn controls(program: &StylesheetProgram, source: &Document, expected: &str) {
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(program, source, "composed", &mut measured).unwrap(),
        expected
    );
    let used = measured.consumed(WorkDomain::XPathNodeVisit);
    assert!(used > 0);
    for limit in [used - 1, used] {
        let mut limits = WorkLimits::unbounded();
        limits.xpath_node_visits = limit;
        let result = execute(
            program,
            source,
            "limit",
            &mut InvocationControl::new(CancellationToken::new(), limits),
        );
        if limit == used {
            assert_eq!(result.unwrap(), expected);
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
    }
    let token = CancellationToken::new();
    token.cancel();
    assert!(
        execute(
            program,
            source,
            "cancel",
            &mut InvocationControl::new(token, WorkLimits::unbounded())
        )
        .unwrap_err()
        .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            program,
            source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn selected_b20_parent_attribute_dispatch() {
    let source = input(
        "<r width='root'><m width='parent'><c width='self'/></m><empty xmlns:p='urn:p' p:width='wrong'><c/></empty></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (focus, expected) in [
            ("r/m/c", "parent|c"),
            ("//c/@width", "self|width"),
            ("r/empty/c", "|c"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:apply-templates select="../@width" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit">wrong</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            for excluded in [
                "../@*",
                "../@p:width",
                "../../@width",
                "../@width[1]",
                "../@width/x",
            ] {
                let error =
                    selected(&[(PRINCIPAL, &xml.replace("../@width", excluded))]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
                assert_eq!(error.location.unwrap().resource, PRINCIPAL);
            }
        }
    }
}

#[test]
fn selected_b20_two_step_child_descendant_dispatch() {
    let source = input(
        "<r><m><a><g/><h><z/></h></a><b xmlns='urn:b'><q/></b>text<!--c--><?p x?></m><empty/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("child::*/child::*", "1/3:g;2/3:h;3/3:q;|m"),
            ("child::*/descendant::*", "1/4:g;2/4:h;3/4:z;4/4:q;|m"),
            ("descendant::*/child::*", "1/4:g;2/4:h;3/4:z;4/4:q;|m"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            controls(
                &selected(&[(PRINCIPAL, &xml.replace("r/m", "r/empty"))]).unwrap(),
                &source,
                "|empty",
            );
            for excluded in [
                "child::*/child::a",
                "descendant::*/descendant::*",
                "child::*/child::*[1]",
                "child::*/child::*/child::*",
                "child::node()/child::*",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b20_named_child_composition() {
    let source = input(
        "<r><m><center><a/><center><b/></center></center><center><c/></center><center xmlns='urn:no'><wrong/></center></m><outside><center><escape/></center></outside><empty/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for suffix in [
            "/child::*",
            "/descendant::*",
            "//child::*",
            "//descendant::*",
            "//*",
        ] {
            let selection = format!("center{suffix}");
            let expected = if suffix == "/child::*" {
                "1/3:a;2/3:center;3/3:c;|m"
            } else {
                "1/4:a;2/4:center;3/4:b;4/4:c;|m"
            };
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            controls(
                &selected(&[(PRINCIPAL, &xml.replace("r/m", "r/empty"))]).unwrap(),
                &source,
                "|empty",
            );
            for excluded in [
                "p:center/descendant::*",
                "center/a/descendant::*",
                "center//descendant::a",
                "center/child::*[1]",
                "center//*/a",
            ] {
                let error =
                    selected(&[(PRINCIPAL, &xml.replace(&selection, excluded))]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
            }
        }
    }
}

#[test]
fn selected_b20_self_node_kinds() {
    let source = input("<r a='v'>text<!--c--><?p v?><child/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("self::text()", "T1/1|;|;|p;|child;"),
            ("self::comment()", "|;C1/1|;|p;|child;"),
            ("self::processing-instruction()", "|;|;P1/1|p;|child;"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="{selection}" mode="visit"/><xsl:for-each select="//r/@a"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:for-each><xsl:for-each select="r"><xsl:for-each select="node()"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/>;</xsl:for-each></xsl:for-each></xsl:template><xsl:template match="text()" mode="visit">T<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/></xsl:template><xsl:template match="comment()" mode="visit">C<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/></xsl:template><xsl:template match="processing-instruction()" mode="visit">P<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/></xsl:template><xsl:template match="*" mode="visit">wrong</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            for excluded in [
                "self::node()",
                "self::processing-instruction('p')",
                "self::text()[1]",
                "self::comment()/..",
            ] {
                let error =
                    selected(&[(PRINCIPAL, &xml.replace(selection, excluded))]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
            }
        }
    }
}

#[test]
fn selected_b21_self_named_existence() {
    let source = input(
        "<r><m k=''><child/></m><m><child xmlns='urn:other'/></m><m xmlns:p='urn:p' p:k='x'/><m><child/></m></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("self::*[child]", "1/1:m;|1;|2;|3;1/1:m;|4;"),
            ("self::*[@k]", "1/1:m;|1;|2;|3;|4;"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="{selection}" mode="visit"/><xsl:for-each select="//m/@k"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:for-each><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="position()"/>;</xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            for excluded in [
                "self::*[@k='']",
                "self::*[child and @k]",
                "self::*[p:child]",
                "self::*[child][1]",
                "self::*[child]/x",
                "self::m[child]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b21_opposite_sibling_composition() {
    let source = input("<r>text<a/><b/><m k='v'/><c/><d xmlns='urn:d'/><!--ignore--><tail/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected, empty_focus) in [
            (
                "preceding-sibling::*/following-sibling::*",
                "1/5:b;2/5:m;3/5:c;4/5:d;5/5:tail;|m",
                "a",
            ),
            (
                "following-sibling::*/preceding-sibling::*",
                "1/5:a;2/5:b;3/5:m;4/5:c;5/5:d;|m",
                "tail",
            ),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            controls(
                &selected(&[(PRINCIPAL, &xml.replace("r/m", &format!("r/{empty_focus}")))])
                    .unwrap(),
                &source,
                &format!("|{empty_focus}"),
            );
            controls(
                &selected(&[(PRINCIPAL, &xml.replace("r/m", "//m/@k"))]).unwrap(),
                &source,
                "|k",
            );
            for excluded in [
                "preceding-sibling::*[1][1]/following-sibling::*",
                "following-sibling::*/preceding-sibling::*[1]",
                "preceding-sibling::a/following-sibling::*",
                "following-sibling::*/following-sibling::*",
                "preceding-sibling::*/following-sibling::*/child::*",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b21_rooted_descendant_wildcard() {
    let source = input("<r a='v'>text<!--c--><?p v?><a><b/></a><n xmlns='urn:n'/><z/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (focus, suffix) in [(".", ""), ("r/a", "a"), ("//r/@a", "a")] {
            let mut xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:apply-templates select="//*" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            if focus == "." {
                xml = xml
                    .replace("<xsl:for-each select=\".\">", "")
                    .replace("</xsl:for-each>", "");
            }
            controls(
                &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                &source,
                &format!("1/5:r;2/5:a;3/5:b;4/5:n;5/5:z;|{suffix}"),
            );
            for excluded in ["//*[1]", "//*/*", "//*|r", "//node()"] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &xml.replace("select=\"//*\"", &format!("select=\"{excluded}\""))
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b21_parent_descendant_name() {
    let source = input(
        "<r><foo>outside</foo><group><m k='v'><foo>nested</foo></m><foo>first<foo>inner</foo></foo><foo xmlns='urn:no'>wrong</foo><foo>last</foo></group><empty/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (focus, expected) in [
            (
                "r/group/m",
                "1/4:nested;2/4:firstinner;3/4:inner;4/4:last;|m",
            ),
            ("//m/@k", "1/1:nested;|k"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:apply-templates select="..//foo" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            let root = xml
                .replace(&format!("<xsl:for-each select=\"{focus}\">"), "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            controls(
                &selected(&[(PRINCIPAL, &xml.replace("..//foo", "..//missing"))]).unwrap(),
                &source,
                if focus == "//m/@k" { "|k" } else { "|m" },
            );
            for excluded in [
                "..//*",
                "..//p:foo",
                "..//foo[1]",
                "..//foo/a",
                "../..//foo",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace("..//foo", excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b21_indexed_first_sibling_composition() {
    let source = input("<r><a/><b/>text<!--c--><m k='v'/><c/><d xmlns='urn:d'/><tail/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (first, second, positions) in [
            (
                "preceding-sibling",
                "following-sibling",
                [
                    (0, ""),
                    (1, "1/4:m;2/4:c;3/4:d;4/4:tail;"),
                    (2, "1/5:b;2/5:m;3/5:c;4/5:d;5/5:tail;"),
                    (99, ""),
                ],
            ),
            (
                "following-sibling",
                "preceding-sibling",
                [
                    (0, ""),
                    (1, "1/3:a;2/3:b;3/3:m;"),
                    (2, "1/4:a;2/4:b;3/4:m;4/4:c;"),
                    (99, ""),
                ],
            ),
        ] {
            for (n, expected) in positions {
                let selection = format!("{first}::*[{n}]/{second}::*");
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
                );
                controls(
                    &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                    &source,
                    &format!("{expected}|m"),
                );
                controls(
                    &selected(&[(PRINCIPAL, &xml.replace("r/m", "//m/@k"))]).unwrap(),
                    &source,
                    "|k",
                );
                for excluded in [
                    "preceding-sibling::*[2]/following-sibling::*[1][1]",
                    "preceding-sibling::*[1+1]/following-sibling::*",
                    "following-sibling::*[2]/following-sibling::*",
                    "preceding-sibling::*[2]/following-sibling::c",
                    "preceding-sibling::*[2]/following-sibling::*/child::*",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &xml.replace(&selection, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b21_both_indexed_sibling_composition() {
    let source = input("<r><a/><b/>text<!--c--><m/><c/><d xmlns='urn:d'/><tail/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("preceding-sibling::*[2]/following-sibling::*[1]", "b"),
            ("preceding-sibling::*[2]/following-sibling::*[4]", "d"),
            ("following-sibling::*[2]/preceding-sibling::*[1]", "c"),
            ("following-sibling::*[2]/preceding-sibling::*[4]", "a"),
            ("preceding-sibling::*[0]/following-sibling::*[1]", ""),
            ("preceding-sibling::*[1]/following-sibling::*[0]", ""),
            ("following-sibling::*[99]/preceding-sibling::*[1]", ""),
            ("following-sibling::*[1]/preceding-sibling::*[99]", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            let expected = if expected.is_empty() {
                "|m".to_string()
            } else {
                format!("1/1:{expected};|m")
            };
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, &expected);
            for excluded in [
                "preceding-sibling::*/following-sibling::*[1]",
                "preceding-sibling::*[2]/following-sibling::*[1]/parent::*",
                "preceding-sibling::*[2]/following-sibling::*[-1]",
                "preceding-sibling::*[2]/following-sibling::*[4294967296]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[path = "attribute_composition_tests.rs"]
mod attributes;

#[test]
fn selected_b22_sibling_union() {
    let source = input("<r><a/><b/>text<!--c--><m k='v'/><c/><d xmlns='urn:d'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            (
                "preceding-sibling::*|following-sibling::*",
                "1/4:a;2/4:b;3/4:c;4/4:d;|m",
            ),
            (
                "following-sibling::* | preceding-sibling::*",
                "1/4:a;2/4:b;3/4:c;4/4:d;|m",
            ),
            (
                "preceding-sibling::*|preceding-sibling::*",
                "1/2:a;2/2:b;|m",
            ),
            (
                "following-sibling::*|following-sibling::*",
                "1/2:c;2/2:d;|m",
            ),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            controls(
                &selected(&[(PRINCIPAL, &xml.replace("r/m", "//m/@k"))]).unwrap(),
                &source,
                "|k",
            );
            controls(
                &selected(&[(PRINCIPAL, &xml.replace("r/m", "r"))]).unwrap(),
                &source,
                "|r",
            );
            let root = xml
                .replace("<xsl:for-each select=\"r/m\">", "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            for excluded in [
                "preceding-sibling::*|child::*",
                "preceding-sibling::*[1]|following-sibling::*",
                "(preceding-sibling::*|following-sibling::*)",
                "preceding-sibling::*|following-sibling::*|self::*",
                "preceding-sibling::a|following-sibling::*",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b22_rooted_ancestor_wildcard() {
    let source = input("<r k='v'><a><leaf/></a><b>text</b><c><!--c--></c><d/><w> </w></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (strip, expected) in [
            ("", "1/5:r;2/5:a;3/5:b;4/5:c;5/5:w;"),
            (
                "<xsl:strip-space elements=\"*\"/>",
                "1/4:r;2/4:a;3/4:b;4/4:c;",
            ),
        ] {
            for (focus, suffix) in [("r/a/leaf", "leaf"), ("//r/@k", "k")] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:apply-templates select="//ancestor::*" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
                );
                controls(
                    &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                    &source,
                    &format!("{expected}|{suffix}"),
                );
                let root = xml
                    .replace(&format!("<xsl:for-each select=\"{focus}\">"), "")
                    .replace("</xsl:for-each>", "");
                controls(
                    &selected(&[(PRINCIPAL, &root)]).unwrap(),
                    &source,
                    &format!("{expected}|"),
                );
                for excluded in [
                    "//ancestor::*[1]",
                    "//ancestor::node()",
                    "//ancestor::r",
                    "//ancestor::*/child::*",
                    ".//ancestor::*",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &xml.replace("//ancestor::*", excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported
                    );
                }
            }
        }
    }
}

#[path = "indexed_composition_tests.rs"]
mod indexed;

#[test]
fn selected_b23_relative_comment_pi_dispatch() {
    let source =
        input("<r k='v'><!--a--><?p one?><x><!--nested--><?q two?></x><!--b--><?q three?></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (selector, expected) in [
            ("./comment()", "a;b;|r"),
            ("./processing-instruction()", "one;three;|r"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{selector}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="comment()" mode="visit"><xsl:value-of select="."/>;</xsl:template><xsl:template match="processing-instruction()" mode="visit"><xsl:value-of select="."/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            for (focus, expected) in [
                ("//r/@k", "|k"),
                (
                    "r/x",
                    if selector == "./comment()" {
                        "nested;|x"
                    } else {
                        "two;|x"
                    },
                ),
            ] {
                let other = xml.replace("select=\"r\"", &format!("select=\"{focus}\""));
                controls(
                    &selected(&[(PRINCIPAL, &other)]).unwrap(),
                    &source,
                    expected,
                );
            }
            let root = xml
                .replace("<xsl:for-each select=\"r\">", "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            for excluded in [
                "./comment()[1]",
                "./processing-instruction('p')",
                ".//comment()",
                "./processing-instruction()[2]",
            ] {
                let error = selected(&[(PRINCIPAL, &xml.replace(selector, excluded))]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
                assert_eq!(error.location.unwrap().resource, PRINCIPAL);
            }
        }
    }
}

#[test]
fn selected_b23_relative_named_descendant_dispatch() {
    let source = input(
        "<r><f><f/><wrap><f/><f xmlns='urn:n'/></wrap></f><other><f/></other><empty k='v'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/f"><xsl:apply-templates select=".//f" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template><xsl:template match="*">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &xml)]).unwrap(),
            &source,
            "1/2:f;2/2:f;|f",
        );
        for (focus, expected) in [
            ("r/other", "1/1:f;|other"),
            ("r/empty", "|empty"),
            ("//empty/@k", "|k"),
        ] {
            controls(
                &selected(&[(
                    PRINCIPAL,
                    &xml.replace("select=\"r/f\"", &format!("select=\"{focus}\"")),
                )])
                .unwrap(),
                &source,
                expected,
            );
        }
        let root = xml
            .replace("<xsl:for-each select=\"r/f\">", "")
            .replace("</xsl:for-each>", "");
        controls(
            &selected(&[(PRINCIPAL, &root)]).unwrap(),
            &source,
            "1/4:f;2/4:f;3/4:f;4/4:f;|",
        );
        for excluded in [".//*", ".//p:f", ".//f[1]", ".//f/x", ".//f|.//x"] {
            let error = selected(&[(PRINCIPAL, &xml.replace(".//f", excluded))]).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b23_position_comparison_iteration() {
    let source = input("<r><a>one</a><noise/><a>two</a><a xmlns='urn:n'>wrong</a><a>three</a></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (predicate, expected) in [
            ("position()>2", "1/1:three;|r"),
            ("position() &lt; 3", "1/2:one;2/2:two;|r"),
            ("position()>=2", "1/2:two;2/2:three;|r"),
            ("position() &lt;= 2", "1/2:one;2/2:two;|r"),
            ("position()!=2", "1/2:one;2/2:three;|r"),
            ("position()=2", "1/1:two;|r"),
            ("position()=0", "|r"),
            ("position()>99", "|r"),
        ] {
            let selection = format!("a[{predicate}]");
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            for excluded in [
                "a[2=position()]",
                "a[position()>-1]",
                "a[position()>1.5]",
                "a[position()>4294967296]",
                "a[position()>last()]",
                "a[position()>1][1]",
                "*[position()>1]",
            ] {
                let error =
                    selected(&[(PRINCIPAL, &xml.replace(&selection, excluded))]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
                assert_eq!(error.location.unwrap().resource, PRINCIPAL);
            }
        }
    }
}

#[test]
fn selected_b23_numeric_child_iteration() {
    let source = input("<r><a>one</a><noise/><a>two</a><a xmlns='urn:n'>wrong</a><a>three</a></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (position, expected) in [
            ("0", "|r"),
            ("1", "1/1:one;|r"),
            ("2", "1/1:two;|r"),
            ("3", "1/1:three;|r"),
            ("4", "|r"),
            ("4294967295", "|r"),
        ] {
            let selection = format!("a[{position}]");
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            for excluded in [
                "a[-1]",
                "a[1.5]",
                "a[4294967296]",
                "a[last()]",
                "a[1][1]",
                "*[1]",
                "text()[1]",
                "a[101-99]",
                "a[1]/x",
            ] {
                let error =
                    selected(&[(PRINCIPAL, &xml.replace(&selection, excluded))]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
                assert_eq!(error.location.unwrap().resource, PRINCIPAL);
            }
        }
    }
}

#[path = "filtered_selection_tests.rs"]
mod filtered;

#[test]
fn selected_b24_element_axis_iteration() {
    let source = input("<r xmlns:p='urn:p'> <before/><m><x/><p:y/></m><n><z/></n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("ancestor-or-self::*", "1/2:r;2/2:m;|m"),
                ("descendant-or-self::*", "1/3:m;2/3:x;3/3:p:y;|m"),
                ("following::*", "1/2:n;2/2:z;|m"),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:for-each>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
                for excluded in [
                    "ancestor-or-self::*[1]",
                    "descendant-or-self::node()",
                    "following::n",
                    "following::*/z",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported,
                        "{excluded}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b24_root_descendant_named_child_iteration() {
    let source = input(
        "<r xmlns:p='urn:p'> <section><title>A</title><wrap><title>wrong</title></wrap><section><title>B</title></section><p:title>wrong</p:title></section><focus/><section><title>C</title></section><p:section><title>wrong</title></p:section></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("//section/title", "1/3:A;2/3:B;3/3:C;|focus"),
                ("//missing/title", "|focus"),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
                for excluded in [
                    "//section/title/x",
                    "//section/title[1]",
                    "//section/*",
                    "//section/p:title",
                    "//p:section/title",
                    "//section/parent::title",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported,
                        "{excluded}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b24_root_descendant_mixed_axis_iteration() {
    use std::fmt::Write as _;
    let source = input(
        "<r xmlns:p='urn:p' attr='not-a-node'> <before>before</before><!--C--><?pre P?><group><inner attr='ignored'><p:nested>N</p:nested></inner><inner/></group><after>A</after><?post Q?></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in [false, true] {
            let whitespace = if strip {
                r#"<xsl:strip-space elements="*"/>"#
            } else {
                ""
            };
            let mut preceding = vec![
                "= ",
                "before=before",
                "=before",
                "=C",
                "pre=P",
                "inner=N",
                "p:nested=N",
                "=N",
            ];
            if strip {
                preceding.remove(0);
            }
            for (selection, values) in [
                ("//inner/preceding::node()", preceding),
                (
                    "//inner/following::node()",
                    vec!["inner=", "after=A", "=A", "post=Q"],
                ),
                ("//missing/preceding::node()", vec![]),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{whitespace}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/group"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>=<xsl:value-of select="."/>;</xsl:for-each>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let mut expected = String::new();
                for (i, value) in values.iter().enumerate() {
                    write!(expected, "{}/{}:{value};", i + 1, values.len()).unwrap();
                }
                expected.push_str("|group");
                controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, &expected);
                for excluded in [
                    "//inner/preceding::node()[1]",
                    "//inner/following::node()/x",
                    "//inner/preceding::*",
                    "//p:inner/preceding::node()",
                    "//inner/ancestor::node()",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported,
                        "{excluded}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b24_named_pi_iteration() {
    let source = input(
        "<?b-pi before?><r> <focus/><x><?b-pi middle?><?B-pi wrong?><?other wrong?></x></r><?b-pi after?>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                (
                    "//processing-instruction('b-pi')",
                    "1/3:b-pi=before;2/3:b-pi=middle;3/3:b-pi=after;|focus",
                ),
                (
                    "//processing-instruction(&quot;b-pi&quot;)",
                    "1/3:b-pi=before;2/3:b-pi=middle;3/3:b-pi=after;|focus",
                ),
                ("//processing-instruction('missing')", "|focus"),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>=<xsl:value-of select="."/>;</xsl:for-each>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
                for excluded in [
                    "//processing-instruction('b-pi')[1]",
                    "//x//processing-instruction('b-pi')[1]",
                    "//processing-instruction($name)",
                    "//processing-instruction('p:name')",
                    "//processing-instruction('')",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported,
                        "{excluded}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b24_descendant_language_iteration() {
    let source = input(
        "<r xml:lang='en' xmlns:p='urn:p'> <para>A</para><g xml:lang='EN-us'><para>B</para></g><g xml:lang='fr'><para>C</para></g><g xml:lang=''><para>D</para></g><p:para>wrong</p:para><focus/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("//para[lang('en')]", "1/2:A;2/2:B;|focus"),
                ("//para[lang('EN-US')]", "1/1:B;|focus"),
                ("//para[lang(&quot;fr&quot;)]", "1/1:C;|focus"),
                ("//para[lang('e')]", "|focus"),
                ("//missing[lang('en')]", "|focus"),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
                for excluded in [
                    "//para[lang($v)]",
                    "//para[lang(@l)]",
                    "//para[lang('en') and true()]",
                    "//para[lang('en')][1]",
                    "//para[lang('en')]/x",
                    "//p:para[lang('en')]",
                    "//*[lang('en')]",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported,
                        "{excluded}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b25_descendant_pi_iteration() {
    let source = input(
        "<?b-pi outside?><r> <focus/><x><?b-pi before?><x><?b-pi middle?><?B-pi wrong?><?other wrong?></x><?b-pi after?></x></r><?b-pi outside?>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                (
                    "//x//processing-instruction('b-pi')",
                    "1/3:b-pi=before;2/3:b-pi=middle;3/3:b-pi=after;|focus",
                ),
                (
                    "//x//processing-instruction(&quot;b-pi&quot;)",
                    "1/3:b-pi=before;2/3:b-pi=middle;3/3:b-pi=after;|focus",
                ),
                ("//x//processing-instruction('missing')", "|focus"),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>=<xsl:value-of select="."/>;</xsl:for-each>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
                for excluded in [
                    "//x//processing-instruction('b-pi')[1]",
                    "//x//processing-instruction('b-pi')[1]",
                    "//x//processing-instruction($name)",
                    "//x//processing-instruction('p:name')",
                    "//x//processing-instruction('')",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &xml.replace(selection, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported,
                        "{excluded}"
                    );
                }
            }
        }
    }
}

#[path = "composition_tests/union_tests.rs"]
mod unions;

#[test]
fn selected_b31_child_attribute_dispatch() {
    let source =
        input("<r xmlns:p='urn:p'><n a='A'/><n p:a='wrong'/><n/><n a='B'/><p:n a='wrong'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="n/@a" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit">wrong-element</xsl:template><xsl:template match="node()" mode="visit" priority="1"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template><xsl:template match="node()">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "AB|r");
        let explicit = style.replace(
            "match=\"node()\" mode=\"visit\"",
            "match=\"@a\" mode=\"visit\"",
        );
        controls(
            &selected(&[(PRINCIPAL, &explicit)]).unwrap(),
            &source,
            "1/2:A;2/2:B;|r",
        );
        controls(
            &selected(&[(PRINCIPAL, &style.replace("n/@a", "n/@missing"))]).unwrap(),
            &source,
            "|r",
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
        for key in ["g/n/@a", "n/@p:a", "p:n/@a", "n/@*", "n/@a[1]"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("n/@a", key))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b31_wildcard_attribute_pattern() {
    let source = input("<r xmlns:p='urn:p'><n a='A'/><n p:a='B'/><n/><n a='C'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="n/@a" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit" priority="10">wrong-element</xsl:template><xsl:template match="node()" mode="visit" priority="10">wrong-node</xsl:template><xsl:template match="@*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>=<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "1/2:a=A;2/2:a=C;|r");
        let qualified = style
            .replace("select=\"r\"", "select=\".//@*\"")
            .replace("select=\"n/@a\"", "select=\".\"");
        controls(
            &selected(&[(PRINCIPAL, &qualified)]).unwrap(),
            &source,
            "1/1:a=A;|a1/1:p:a=B;|p:a1/1:a=C;|a",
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
        for pattern in ["@a[1]", "@p:a", "@*|n", "@*[1]"] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("match=\"@*\"", &format!("match=\"{pattern}\""))
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported,
                "{pattern}"
            );
        }
    }
}

#[test]
fn selected_b31_wildcard_attribute_dispatch() {
    let source = input("<r xmlns:p='urn:p'><n a='A'/><n p:a='B'/><n/><n a='X' b='X'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for selection in ["@*", "attribute::*"] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit" priority="10">wrong-element</xsl:template><xsl:template match="node()" mode="visit" priority="10">wrong-node</xsl:template><xsl:template match="@*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&compiled, &source, "1/1:A;|n1/1:B;|n|n1/2:X;2/2:X;|n");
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
            for excluded in [
                "@a[1]",
                "attribute::a[1]",
                "@*[last()]",
                "attribute::*[last()]",
                "@*|n",
                "@*/self::node()[1]",
            ] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace(
                            &format!("select=\"{selection}\""),
                            &format!("select=\"{excluded}\"")
                        )
                    )])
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
fn selected_b31_named_attribute_dispatch() {
    let source = input("<r xmlns:p='urn:p'><n a='A'/><n p:a='B'/><n/><n a='X' b='X'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for selection in ["@a", "attribute::a"] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit" priority="10">wrong-element</xsl:template><xsl:template match="node()" mode="visit" priority="10">wrong-node</xsl:template><xsl:template match="@*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&compiled, &source, "1/1:A;|n|n|n1/1:X;|n");
            let builtin = style.replace(
                r#"<xsl:template match="@*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template>"#,
                "",
            );
            controls(
                &selected(&[(PRINCIPAL, &builtin)]).unwrap(),
                &source,
                "A|n|n|nX|n",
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
            for excluded in [
                "@a[1]",
                "attribute::a[1]",
                "@*[last()]",
                "attribute::*[last()]",
                "@a|*",
                "@*/self::node()[1]",
            ] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace(
                            &format!("select=\"{selection}\""),
                            &format!("select=\"{excluded}\"")
                        )
                    )])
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
fn selected_b31_explicit_wildcard_patterns() {
    let source = input("<r xmlns:p='urn:p' a='A' p:a='B'><n>N</n><p:n>P</p:n><!--ignored--></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (pattern, abbreviation, selection, expected) in [
            ("attribute::*", "@*", "@a", "1/1:a=A;|r"),
            ("child::*", "*", "*", "1/2:n=N;2/2:p:n=P;|r"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="{abbreviation}" mode="visit">earlier</xsl:template><xsl:template match="{pattern}" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>=<xsl:value-of select="."/>;</xsl:template><xsl:template match="{pattern}">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&compiled, &source, expected);
            let abbreviated = style.replace(pattern, abbreviation);
            controls(
                &selected(&[(PRINCIPAL, &abbreviated)]).unwrap(),
                &source,
                expected,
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
            for excluded in [
                format!("{pattern}[1]"),
                format!("{pattern}|n"),
                "attribute::a".to_owned(),
            ] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace(
                            &format!("match=\"{pattern}\""),
                            &format!("match=\"{excluded}\"")
                        )
                    )])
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
fn selected_b31_named_attribute_pattern() {
    let source = input("<r xmlns:p='urn:p'><n a='A'/><n p:a='B'/><n b='C'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:apply-templates select="@*" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="@a" mode="visit">named:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*" mode="visit">wild:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@a">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "named:A;|nwild:B;|nwild:C;|n");
        let priority = style.replace(
            r#"match="@*" mode="visit""#,
            r#"match="@*" mode="visit" priority="1""#,
        );
        controls(
            &selected(&[(PRINCIPAL, &priority)]).unwrap(),
            &source,
            "wild:A;|nwild:B;|nwild:C;|n",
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
        for excluded in ["@a[1]", "@p:a", "@p:*", "attribute::a", "@a|text()", "n/@a"] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace(r#"match="@a""#, &format!("match=\"{excluded}\""))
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
fn selected_b31_rooted_child_dispatch() {
    let source = input(
        "<r xmlns:p='urn:p'><n>A</n><p:n>wrong</p:n><n>B</n><focus><r><n>wrong</n></r></focus></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:apply-templates select="/r/n" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="n" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template><xsl:template match="n">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "1/2:A;2/2:B;|focus");
        controls(
            &selected(&[(PRINCIPAL, &style.replace("/r/n", "/r/absent"))]).unwrap(),
            &source,
            "|focus",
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
        for excluded in [
            "/",
            "/r/*",
            "/r/p:n",
            "/r/n[1]",
            "/r/@n",
            "/r/n|/r/@a",
            "/r/a/b/c/d/e/f/g/h",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("/r/n", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b31_rooted_descendant_attribute_dispatch() {
    let source = input("<r xmlns:p='urn:p' a='A'><n p:a='B'/><n a='C'/><focus/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("//@a", "1/2:a=A;2/2:a=C;|focus"),
            ("//@*", "1/3:a=A;2/3:p:a=B;3/3:a=C;|focus"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="@*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>=<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&compiled, &source, expected);
            controls(
                &selected(&[(PRINCIPAL, &style.replace(selection, "//@missing"))]).unwrap(),
                &source,
                "|focus",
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
            for excluded in ["//@p:a", "//@a[1]", "//@*/self::node()", "//@a|/r"] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace(selection, excluded))])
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
fn selected_b31_last_sibling_name() {
    let source = input("<r xmlns:p='urn:p'><first/><near/><focus/><after/><p:last/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:value-of select="name(preceding-sibling::*[last()])"/>|<xsl:value-of select="name(following-sibling::*[last()])"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "first|p:last|focus");
        controls(&compiled, &input("<r><focus/></r>"), "||focus");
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
        for excluded in [
            "name(preceding-sibling::*[last()-1])",
            "name(following-sibling::*[last()-1])",
        ] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("name(preceding-sibling::*[last()])", excluded)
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
fn selected_b31_kind_pattern_union() {
    let source = input("<r a='A'><n>N</n><!--C--><?pi P?>T</r>");
    for version in ["1.0", "2.0", "3.0"] {
        for pattern in [
            "@*|*|text()|comment()|processing-instruction()",
            "@* | node() | *",
            "attribute::*|child::*|node()",
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="@*" mode="visit"/><xsl:apply-templates select="node()" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="{pattern}" mode="visit"><xsl:value-of select="."/>;</xsl:template><xsl:template match="n" mode="visit">named;</xsl:template><xsl:template match="{pattern}">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&compiled, &source, "A;named;C;P;T;|r");
            let priority = style.replace(
                &format!("match=\"{pattern}\" mode=\"visit\""),
                &format!("match=\"{pattern}\" mode=\"visit\" priority=\"1\""),
            );
            controls(
                &selected(&[(PRINCIPAL, &priority)]).unwrap(),
                &source,
                "A;N;C;P;T;|r",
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
            for excluded in ["@a|*", "@*|n", "@*|text()[1]", "@*|*|*|*|*|*|*|*|*"] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace(pattern, excluded))])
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
fn selected_b31_kind_selection_union() {
    let source = input("<r a='A'><n>N</n><!--C--><?pi P?>T</r>");
    for version in ["1.0", "2.0", "3.0"] {
        for selection in [
            "*|@*|comment()|processing-instruction()|text()",
            "node()|@*|*",
            "attribute::*|child::*|node()",
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="@*|node()" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*|node()">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&compiled, &source, "1/5:A;2/5:N;3/5:C;4/5:P;5/5:T;|r");
            controls(&compiled, &input("<r/>"), "|r");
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
            for excluded in ["@a|node()", "@*|node()[1]", "@*|r/n", "@*|*|*|*|*|*|*|*|*"] {
                let refused = style.replace(
                    &format!("select=\"{selection}\""),
                    &format!("select=\"{excluded}\""),
                );
                assert_eq!(
                    selected(&[(PRINCIPAL, &refused)]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{excluded}"
                );
            }
        }
    }
}

#[test]
fn selected_b31_indexed_attribute_dispatch() {
    let source = input("<r xmlns:p='urn:p' a='X' p:b='X' c='X'/>");
    for version in ["1.0", "2.0", "3.0"] {
        for prefix in ["@*", "attribute::*"] {
            for (index, expected) in [
                (0, "|r"),
                (1, "1/1:X;|r"),
                (2, "1/1:X;|r"),
                (3, "1/1:X;|r"),
                (4, "|r"),
            ] {
                let selection = format!("{prefix}[{index}]");
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="@*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template><xsl:template match="@*">wrong-mode</xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                controls(&compiled, &source, expected);
                controls(&compiled, &input("<r/>"), "|r");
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
                for excluded in [
                    "@*[last()]",
                    "@*[1+1]",
                    "@a[1]",
                    "@*[1][1]",
                    "@*[4294967296]",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &style.replace(&selection, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported,
                        "{excluded}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b31_attribute_self_dispatch() {
    for version in ["1.0", "2.0", "3.0"] {
        for selection in ["@*/self::node()", "@*/.", "@*/descendant-or-self::node()"] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="@*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>=<xsl:value-of select="."/>:<xsl:value-of select="name(..)"/>;</xsl:template><xsl:template match="@*">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let source =
                input("<r xmlns:p='urn:p' p:a='A'><n>not-a-descendant-of-attribute</n></r>");
            controls(&compiled, &source, "1/1:p:a=A:r;|r");
            controls(&compiled, &input("<r xmlns:p='urn:p'><n/></r>"), "|r");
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
            for excluded in [
                "@*/self::node()[1]",
                "@*/descendant-or-self::node()[1]",
                "@*/self::node()/..",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace(selection, excluded))])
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
fn selected_b31_self_axis_conditions() {
    let source = input("<r a='A'>T</r>");
    let checks = r#"<xsl:if test="self::node()">N</xsl:if><xsl:if test="self::*">E</xsl:if><xsl:if test="self::r">R</xsl:if><xsl:choose><xsl:when test="self::text()">T</xsl:when><xsl:otherwise>-</xsl:otherwise></xsl:choose>;"#;
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="{version}"><xsl:output method="text"/><xsl:template match="/">{checks}<xsl:for-each select="r">{checks}<xsl:apply-templates select="@*|text()" mode="visit"/></xsl:for-each></xsl:template><xsl:template match="@*|text()" mode="visit">{checks}</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "N-;NER-;N-;NT;");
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
        for excluded in [
            "self::p:r",
            "self::node()[1]",
            "self::comment()",
            "self::r/a",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("self::node()", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}
