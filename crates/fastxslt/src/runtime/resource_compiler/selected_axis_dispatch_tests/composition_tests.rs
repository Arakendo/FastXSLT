//! Bounded composed-axis dispatch admission and shared navigation controls.
use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

pub(super) fn input(xml: &str) -> Document {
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

pub(super) fn controls(program: &StylesheetProgram, source: &Document, expected: &str) {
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
                "./processing-instruction('p')[1]",
                ".//comment()[1]",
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
        for pattern in ["@a[1]", "@p:a[1]", "@*|n", "@*[1]"] {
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
        for excluded in [
            "@a[1]",
            "@p:a[1]",
            "@p:*[1]",
            "attribute::a",
            "@a|text()",
            "n/@a",
        ] {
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
        let root = style
            .replace("/r/n", "/")
            .replace(r#"match="n" mode="visit""#, r#"match="/" mode="visit""#);
        controls(
            &selected(&[(PRINCIPAL, &root)]).unwrap(),
            &source,
            "1/1:AwrongBwrong;|focus",
        );
        let indexed = style.replace("/r/n", "/r/n[1]");
        let result = selected(&[(PRINCIPAL, &indexed)]);
        if version == "1.0" {
            controls(&result.unwrap(), &source, "1/1:A;|focus");
        } else {
            assert_eq!(result.unwrap_err().code, "FXAR0031");
        }
        for excluded in [
            "/r/*",
            "/r/p:n",
            "/r/n[2]",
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

#[test]
fn selected_b31_qualified_element_pattern() {
    let source = input(
        "<r xmlns:q='urn:one' xmlns:d='urn:one' xmlns:z='urn:two'><q:n>A</q:n><d:n>B</d:n><n>C</n><z:n>D</z:n></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:one" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/*" mode="visit"/></xsl:template><xsl:template match="p:n" mode="visit"><xsl:value-of select="."/></xsl:template><xsl:template match="*" mode="visit">W</xsl:template><xsl:template match="p:n">wrong-mode</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, "ABWW");
        controls(
            &selected(&[(PRINCIPAL, &style.replace("urn:one", "urn:two"))]).unwrap(),
            &source,
            "WWWD",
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
        assert_eq!(
            selected(&[(PRINCIPAL, &style.replace("p:n", "absent:n"))])
                .unwrap_err()
                .category,
            FailureCategory::Invalid
        );
        for excluded in ["p:*[1]", "@p:n[1]", "p:n[1]", "p:n|text()", "r/p:n"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("p:n", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b31_direct_child_name_functions() {
    let source = input("<r xmlns:q='urn:one'><q:n>A</q:n><q:n>B</q:n><n>C</n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (function, named, wildcard, plain) in [
            ("name", "q:n", "q:n", "n"),
            ("local-name", "n", "n", "n"),
            ("namespace-uri", "urn:one", "urn:one", ""),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:one" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{function}(p:n)"/>|<xsl:value-of select="{function}(*)"/>|<xsl:value-of select="{function}(n)"/>|<xsl:value-of select="{function}(missing)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&compiled, &source, &format!("{named}|{wildcard}|{plain}|"));
            controls(&compiled, &input("<r/>"), "|||");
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
            let failure = selected(&[(PRINCIPAL, &style.replace("p:n", "absent:n"))]).unwrap_err();
            assert_eq!(
                failure.category,
                FailureCategory::Invalid,
                "{function} version {version}: {failure:?}"
            );
            for excluded in [
                "local-name(p:n[last()-1])",
                "namespace-uri(p:*)",
                "local-name(p:n|n)",
            ] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace(&format!("{function}(p:n)"), excluded)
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
fn selected_b31_qualified_child_attribute_names() {
    let source = input(
        "<r xmlns:q='urn:one' xmlns:z='urn:attr'><q:n a='x' z:a='1'/><q:n z:a='2'/><n z:a='3'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (function, expected) in [
            ("name", "z:a|a|z:a|"),
            ("local-name", "a|a|a|"),
            ("namespace-uri", "urn:attr||urn:attr|"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:one" xmlns:t="urn:attr" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{function}(p:n/@t:a)"/>|<xsl:value-of select="{function}(p:n/@a)"/>|<xsl:value-of select="{function}(n/@t:a)"/>|<xsl:value-of select="{function}(p:n/@t:missing)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&compiled, &source, expected);
            controls(&compiled, &input("<r/>"), "|||");
            for invalid in ["absent:n/@t:a", "p:n/@absent:a"] {
                let error =
                    selected(&[(PRINCIPAL, &style.replace("p:n/@t:a", invalid))]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Invalid, "{error:?}");
                assert_eq!(error.code, "XPST0081");
            }
            for excluded in ["p:*/@t:a", "p:n/@t:*", "p:n/@t:a[1]", "p:n/x/@t:a"] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("p:n/@t:a", excluded))])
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
fn selected_b31_context_name_conditions() {
    let source = input("<r a='A' xmlns:p='urn:one'>T<!--C--><?pi D?><p:n/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:if test="name()=''">D|</xsl:if><xsl:apply-templates select="r"/></xsl:template><xsl:template match="*|@*|text()|comment()|processing-instruction()"><xsl:choose><xsl:when test="name(.)!=''"><xsl:value-of select="name()"/></xsl:when><xsl:otherwise>empty</xsl:otherwise></xsl:choose><xsl:if test="'p:n'=name()">Q</xsl:if>;<xsl:apply-templates select="@*|node()"/></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&program, &source, "D|r;a;empty;empty;pi;p:nQ;");
        for expression in ["name(n)='n'", "name()>''", "name()=name()"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("name(.)!=''", expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
        let invalid = style.replace(r#"<xsl:value-of select="name()"/>"#, "<xsl:value-of/>");
        assert!(selected(&[(PRINCIPAL, &invalid)]).is_err());
    }
}

#[test]
fn selected_b31_context_string_inequality() {
    let source = input("<r a='A'>T<!--C--><?pi D?><e/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:if test=".!=''">D</xsl:if><xsl:if test="'T'!=.">BAD</xsl:if><xsl:apply-templates select="r"/></xsl:template><xsl:template match="*|@*|text()|comment()|processing-instruction()"><xsl:value-of select="name()"/><xsl:choose><xsl:when test=".!=''">N</xsl:when><xsl:otherwise>E</xsl:otherwise></xsl:choose>;<xsl:apply-templates select="@*|node()"/></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&program, &source, "DrN;aN;N;N;piN;eE;");
        controls(&program, &input("<r><!--C--><?pi D?></r>"), "BADrE;N;piN;");
        for expression in ["n!=''", ".>''", ".!=name()"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace(".!=''", expression))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b31_qualified_two_child_names() {
    let source = input(
        "<r xmlns:q='urn:one' xmlns:z='urn:two'><q:n><z:c/><z:c/><c/></q:n><q:n><z:c/></q:n><n><z:c/></n></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (function, expected) in [
            ("name", "z:c|c|z:c|"),
            ("local-name", "c|c|c|"),
            ("namespace-uri", "urn:two||urn:two|"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:one" xmlns:t="urn:two" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{function}(p:n/t:c)"/>|<xsl:value-of select="{function}(p:n/c)"/>|<xsl:value-of select="{function}(n/t:c)"/>|<xsl:value-of select="{function}(p:n/t:missing)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&compiled, &source, expected);
            controls(&compiled, &input("<r/>"), "|||");
            for invalid in ["absent:n/t:c", "p:n/absent:c"] {
                let error =
                    selected(&[(PRINCIPAL, &style.replace("p:n/t:c", invalid))]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Invalid, "{error:?}");
                assert_eq!(error.code, "XPST0081");
            }
            for excluded in ["p:n/t:*", "p:n/t:c[1]", "p:n/t:c/x", "p:n/@t:*"] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("p:n/t:c", excluded))])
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
fn selected_b31_ancestor_self_node_count() {
    let source = input("<r a='A'>T<!--C--><?pi D?><e><f/></e></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="count(ancestor-or-self::node())"/>|<xsl:apply-templates select="r"/></xsl:template><xsl:template match="*|@*|text()|comment()|processing-instruction()"><xsl:value-of select="name()"/>:<xsl:value-of select="count(ancestor-or-self::node())"/>;<xsl:apply-templates select="@*|node()"/></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&program, &source, "1|r:2;a:3;:3;:3;pi:3;e:3;f:4;");
        controls(&program, &input("<r/>"), "1|r:2;");
        for expression in ["count(ancestor-or-self::node()[1])", "count(namespace::*)"] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("count(ancestor-or-self::node())", expression)
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b31_ancestor_self_node_dispatch() {
    let source = input("<r a='A'><e b='B'><f/></e></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("r/e/@b", "1/4:D;2/4:r;3/4:e;4/4:b;|b"),
            ("r/e", "1/3:D;2/3:r;3/3:e;|e"),
            ("r/e/f", "1/4:D;2/4:r;3/4:e;4/4:f;|f"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{selection}"><xsl:apply-templates select="ancestor-or-self::node()" mode="census"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template><xsl:template match="/" mode="census"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:D;</xsl:template><xsl:template match="*|@*" mode="census"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template><xsl:template match="*">WRONG</xsl:template></xsl:stylesheet>"#
            );
            let program = selected(&[(PRINCIPAL, &style)]).unwrap();
            controls(&program, &source, expected);
            controls(&program, &input("<r/>"), "");
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("ancestor-or-self::node()", "ancestor-or-self::node()[1]")
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b31_wildcard_element_values() {
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="//*"/>|<xsl:for-each select="r"><xsl:value-of select="*"/></xsl:for-each>|<xsl:for-each select="r/@a"><xsl:value-of select="*"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(
            &program,
            &input("<r a='ATTR'>OUT<a>A<!--C--><?pi D?><b>B</b></a><z>Z</z></r>"),
            "OUTABZ|AB|",
        );
        controls(&program, &input("<r><a/><z>Z</z></r>"), "Z||");
        controls(&program, &input("<r/>"), "||");
        for expression in ["//*[1]", "//*|//n", "//namespace::*"] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace(r#"select="//*""#, &format!(r#"select="{expression}""#))
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b31_bare_variable_predicate_types() {
    let source = input("<doc idx='2'><item>A</item><item>B</item></doc>");
    for version in ["1.0", "2.0", "3.0"] {
        for (binding, expected) in [
            (r#"<xsl:variable name="n">2</xsl:variable>"#, "A"),
            (r#"<xsl:variable name="n" select="'2'"/>"#, "A"),
            (r#"<xsl:variable name="n" select="''"/>"#, ""),
            (r#"<xsl:variable name="n" select="@idx"/>"#, "A"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="doc">{binding}<xsl:value-of select="item[$n]"/></xsl:template></xsl:stylesheet>"#
            );
            let program =
                selected(&[(PRINCIPAL, &style)]).unwrap_or_else(|e| panic!("{binding}: {e:?}"));
            let actual = execute(
                &program,
                &source,
                "typed-predicate",
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            assert_eq!(actual, expected, "version {version}: {binding}");
            controls(&program, &source, expected);
        }
    }
}

#[test]
fn selected_b31_filtered_namespace_scalars() {
    for version in ["1.0", "2.0", "3.0"] {
        for (xml, prefix, expected) in [
            ("<r xmlns:p='urn:p' xmlns:q='urn:q'/>", "xml", "2|p|p|"),
            ("<r xmlns='urn:d' xmlns:p='urn:p'/>", "xml", "2|||"),
            ("<r/>", "xml", "0|||"),
            ("<r/>", "absent", "1|xml|xml|"),
            ("<r xmlns='urn:d'/>", "", "1|xml|xml|"),
        ] {
            let source = input(xml);
            let body = ["count", "name", "local-name", "namespace-uri"]
                .map(|function| {
                    format!(
                        r#"<xsl:value-of select="{function}(namespace::*[name(.)!='{prefix}'])"/>"#
                    )
                })
                .join("<xsl:text>|</xsl:text>");
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="*">{body}</xsl:template></xsl:stylesheet>"#
            );
            let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            controls(&program, &source, expected);
        }
    }
}

#[test]
fn selected_b31_namespace_scalar_boundaries() {
    let source = input("<r xmlns:p='urn:p' a='value'>text</r>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
            )
        };
        let value = r#"<xsl:value-of select="count(namespace::*[name(.)!='xml'])"/>"#;
        let focus_sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">{value}<xsl:apply-templates select="r"/></xsl:template><xsl:template match="r"><xsl:apply-templates select="@*"/><xsl:apply-templates select="text()"/></xsl:template><xsl:template match="@*|text()">{value}</xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &focus_sheet)]).unwrap();
        controls(&program, &source, "000");
        for expression in [
            "count(namespace::*[name(.)='xml'])".to_owned(),
            "count(namespace::*[string(.)!='urn:p'])".to_owned(),
            "count(namespace::*[name(.)!='xml'][1])".to_owned(),
            "count(/*/namespace::*[name(.)!='xml'])".to_owned(),
            format!("count(namespace::*[name(.)!='{}'])", "p".repeat(129)),
        ] {
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &sheet(&format!(r#"<xsl:value-of select="{expression}"/>"#))
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b32_context_name_avt() {
    let source = input("<r xmlns:p='urn:p'><p:n p:a='v'/><n a='w'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out root="{{name(.)}}"><xsl:for-each select="r/*"><n name="{{name(.)}}"><xsl:for-each select="@*"><a name="{{name(.)}}"/></xsl:for-each></n></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        let expected = r#"<out root=""><n name="p:n"><a name="p:a"></a></n><n name="n"><a name="a"></a></n></out>"#;
        controls(&program, &source, expected);
        let implicit = style.replace("{name(.)}", "{name()}");
        let result = selected(&[(PRINCIPAL, &implicit)]);
        if version == "1.0" {
            controls(&result.unwrap(), &source, expected);
        } else {
            assert_eq!(result.unwrap_err().category, FailureCategory::Unsupported);
        }
        for excluded in [
            "{name(..)}",
            "prefix{name()}",
            "prefix{name(.)}",
            "{local-name(.)}",
            "{count(child::*)}",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("{name(.)}", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_namespace_count_avt() {
    let source = input("<r xmlns:p='urn:p'><p:n p:a='v'/><n a='w'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out count="{{count(namespace::*)}}"><xsl:for-each select="r/*"><n count="{{count(namespace::*)}}"><xsl:for-each select="@*"><a count="{{count(namespace::*)}}"/></xsl:for-each></n></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(
            &program,
            &source,
            r#"<out count="0"><n count="2"><a count="0"></a></n><n count="2"><a count="0"></a></n></out>"#,
        );
        for excluded in [
            "{count(child::*)}",
            "prefix{count(namespace::*)}",
            "{count(namespace::p)}",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("{count(namespace::*)}", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_context_string_avt() {
    let source = input("<r><n a='&quot;&amp;'>A&amp;B<x>C</x>D</n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out v="{{.}}"><xsl:for-each select="r/n"><n v="{{.}}"><xsl:for-each select="@*"><a v="{{.}}"/></xsl:for-each></n></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(
            &program,
            &source,
            r#"<out v="A&amp;BCD"><n v="A&amp;BCD"><a v="&quot;&amp;"></a></n></out>"#,
        );
        for excluded in ["{ . }", "prefix{.}", "{string(.)}", "{text()}"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("{.}", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_named_attribute_avt() {
    let source = input("<r xmlns:p='urn:p'><n a='&quot;&amp;'/><n p:a='wrong'/><n/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out v="{{@a}}"><xsl:for-each select="r/n"><n v="{{@a}}"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(
            &program,
            &source,
            r#"<out v=""><n v="&quot;&amp;"></n><n v=""></n><n v=""></n></out>"#,
        );
        for excluded in ["{ @a }", "prefix{@a}", "{@*}", "{@a[1]}", "{attribute::a}"] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("{@a}", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b32_static_brace_avt() {
    let source = input("<r><n/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (lexical, expected) in [
            ("{{font:helvetica}}", "{font:helvetica}"),
            ("{{", "{"),
            ("}}", "}"),
            ("{{{{}}}}", "{{}}"),
            ("a{{}}z", "a{}z"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="r/n"><n v="{lexical}"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
            );
            controls(
                &selected(&[(PRINCIPAL, &style)]).unwrap(),
                &source,
                &format!(r#"<out><n v="{expected}"></n></out>"#),
            );
            for excluded in ["{", "}", "{{{.}}}", "{{x}{.}", "{unknown()}"] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace(lexical, excluded))])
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
fn selected_relative_descendant_comment_and_text_dispatch() {
    let source = input(
        "<r>outside<a>A<!--first--><b> <!--nested--></b>C<?p ignored?><!--last--></a>tail<!--outside--></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (strip, expected) in [
            ("", "first;nested;last;|A; ;C;"),
            ("<xsl:strip-space elements='*'/>", "first;nested;last;|A;C;"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/a"><xsl:apply-templates select=".//comment()" mode="visit"/>|<xsl:apply-templates select=".//text()" mode="visit"/></xsl:for-each></xsl:template><xsl:template match="comment()" mode="visit"><xsl:value-of select="."/>;</xsl:template><xsl:template match="text()" mode="visit"><xsl:value-of select="."/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(
                &selected(&[(PRINCIPAL, &style)]).unwrap(),
                &source,
                expected,
            );
            for excluded in [
                ".//text()[1]",
                ".//text()|.//comment()",
                ".//processing-instruction()",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace(".//text()", excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}
#[test]
fn selected_rooted_descendant_wildcard_children_dispatch() {
    let source = input(
        "<r xmlns:p='urn:other'><seed/><item attr='skip'>text<!--skip--><?pi skip?><p:a/><item><b/></item><z/></item><p:item><wrong/></p:item><group><item><end/></item></group></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/seed"><xsl:apply-templates select="//item/*"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="name()"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(
            &compiled,
            &source,
            "p:a:1/5;item:2/5;b:3/5;z:4/5;end:5/5;|seed",
        );
        for empty in [
            "<r><seed/></r>",
            "<r><seed/><item>text<!--empty--></item></r>",
        ] {
            controls(&compiled, &input(empty), "|seed");
        }
    }
}

#[test]
fn selected_rooted_descendant_wildcard_children_dispatch_bounds() {
    let sheet = |select: &str, attrs: &str, body: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:q="urn:q"><xsl:template match="/"><xsl:apply-templates select="{select}" {attrs}>{body}</xsl:apply-templates></xsl:template></xsl:stylesheet>"#
        )
    };
    let name = "a".repeat(4096 - "//".len() - "/*".len());
    let edge = format!("//{name}/*");
    assert_eq!(edge.len(), 4096);
    assert!(selected(&[(PRINCIPAL, &sheet(&edge, "", ""))]).is_ok());
    let overlong = format!("//{name}a/*");
    for (select, attrs, body) in [
        (overlong.as_str(), "", ""),
        ("//q:item/*", "", ""),
        ("//&#xe9;/*", "", ""),
        ("//item/*[1]", "", ""),
        ("//item[1]/*", "", ""),
        ("//item/*|//other/*", "", ""),
        ("//item/*/sub", "", ""),
        ("//item/*", "mode='m'", ""),
        ("//item/*", "", "<xsl:sort/>"),
        ("//item/*", "", "<xsl:with-param name='p' select='1'/>"),
    ] {
        let failure = selected(&[(PRINCIPAL, &sheet(select, attrs, body))]).unwrap_err();
        assert_eq!(
            failure.category,
            FailureCategory::Unsupported,
            "{select} {attrs} {body}"
        );
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn rooted_ancestor_or_self_dispatch_deduplicates_in_document_order() {
    let source = input(
        "<r id='R'><seed/><a id='A'><m id='1'/><m id='2'/></a><a id='B'><m id='3'/></a><a id='C'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
          <xsl:output method="text"/>
          <xsl:template match="/"><xsl:for-each select="r/seed"><xsl:apply-templates select="/r/a/m/ancestor-or-self::*"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template>
          <xsl:template match="*"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
        </xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        controls(
            &program,
            &source,
            "R:1/6;A:2/6;1:3/6;2:4/6;B:5/6;3:6/6;|seed",
        );
        controls(&program, &input("<r><seed/><a/></r>"), "|seed");
    }
}

#[test]
fn rooted_ancestor_or_self_dispatch_limits() {
    let compile = |path: &str, attrs: &str, body: &str| {
        let xml = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p"><xsl:template match="/"><xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates></xsl:template></xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    let suffix = "/ancestor-or-self::*";
    let long = "a".repeat(4096 - 1 - suffix.len());
    for root in [format!("/{long}"), "/a".repeat(8)] {
        assert!(compile(&format!("{root}{suffix}"), "", "").is_ok());
        assert_eq!(
            compile(&format!("/a{root}{suffix}"), "", "")
                .unwrap_err()
                .category,
            FailureCategory::Unsupported
        );
    }
    for (path, attrs, body) in [
        ("r/a/ancestor-or-self::*", "", ""),
        ("/r/p:a/ancestor-or-self::*", "", ""),
        ("/r/a[1]/ancestor-or-self::*", "", ""),
        ("/r/a/ancestor::*", "", ""),
        ("/r/a/ancestor-or-self::*", "mode='m'", ""),
        ("/r/a/ancestor-or-self::*", "", "<xsl:sort/>"),
        (
            "/r/a/ancestor-or-self::*",
            "",
            "<xsl:with-param name='v' select='1'/>",
        ),
    ] {
        assert_eq!(
            compile(path, attrs, body).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path} {attrs} {body}"
        );
    }
}

#[test]
fn upward_node_dispatch_includes_document_and_restores_focus() {
    let source = input("<r><a><m/></a></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (axis, recurse, expected) in [
            (
                "parent::node()",
                r#"<xsl:apply-templates select="parent::node()" mode="up"/>"#,
                "a:1/1;r:1/1;root:1/1;|m",
            ),
            ("ancestor::node()", "", "root:1/3;r:2/3;a:3/3;|m"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
              <xsl:output method="text"/>
              <xsl:template match="/">
                <xsl:apply-templates select="{axis}"/>
                <xsl:for-each select="r/a/m"><xsl:apply-templates select="{axis}" mode="up"/>|<xsl:value-of select="name()"/></xsl:for-each>
              </xsl:template>
              <xsl:template match="/" mode="up">root:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;<xsl:apply-templates select="{axis}" mode="up"/></xsl:template>
              <xsl:template match="node()" mode="up"><xsl:value-of select="name()"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;{recurse}</xsl:template>
              <xsl:template match="*">wrong-mode</xsl:template>
            </xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            controls(&compiled, &source, expected);
            for child in ["<xsl:sort/>", "<xsl:with-param name='x' select='1'/>"] {
                let bad = xml.replace(
                    &format!(r#"<xsl:apply-templates select="{axis}"/>"#),
                    &format!(
                        r#"<xsl:apply-templates select="{axis}">{child}</xsl:apply-templates>"#
                    ),
                );
                assert_eq!(
                    selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn named_mode_root_dispatch_restores_nested_caller_focus() {
    let source = input("<!--before--><r><a><!--inner--></a><a/></r><!--after-->");
    let call = r#"<xsl:apply-templates select="/" mode="top"/>"#;
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:mode">
              <xsl:output method="text"/>
              <xsl:template match="/"><xsl:apply-templates select="r/a"/></xsl:template>
              <xsl:template match="a">{call}|<xsl:value-of select="name()"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
              <xsl:template match="/" mode="top"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:apply-templates select="comment()" mode="top"/></xsl:template>
              <xsl:template match="comment()" mode="top"><xsl:value-of select="."/></xsl:template>
              <xsl:template match="comment()">wrong</xsl:template>
            </xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        controls(
            &program,
            &source,
            "1/1:beforeafter|a:1/2;1/1:beforeafter|a:2/2;",
        );
        for invalid in [
            r#"<xsl:apply-templates select="/"/>"#,
            r#"<xsl:apply-templates select="/" mode="p:top"/>"#,
            r#"<xsl:apply-templates select="/" mode="top"><xsl:sort/></xsl:apply-templates>"#,
            r#"<xsl:apply-templates select="/" mode="top"><xsl:with-param name="x" select="1"/></xsl:apply-templates>"#,
        ] {
            let error = selected(&[(PRINCIPAL, &sheet.replace(call, invalid))]).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b41_qualified_descendant_dispatch_uses_expanded_names() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:target">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:for-each select="r/group"><xsl:apply-templates select=".//p:sub"/>|<xsl:value-of select="name()"/></xsl:for-each>
        </xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/>;</xsl:template>
    </xsl:stylesheet>"#;
    let program = selected(&[(PRINCIPAL, sheet)]).unwrap();
    let source = input(
        "<r xmlns:q='urn:target' xmlns:p='urn:other'><q:sub/><group><q:sub id='A'/><q:other/><wrap><sub xmlns='urn:target' id='B'/></wrap><p:sub/><sub/></group><group/></r>",
    );
    controls(&program, &source, "1/2:A;2/2:B;|group|group");
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("p:sub", "missing:sub"),
        sheet.replace("p:sub", "p:*"),
        sheet.replace("p:sub", "p:sub[1]"),
        sheet.replace("p:sub", "p:sub/leaf"),
        sheet.replace("apply-templates select", "apply-templates mode='m' select"),
        sheet.replace(
            r#"p:sub"/>"#,
            r#"p:sub"><xsl:sort select="."/></xsl:apply-templates>"#,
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
fn selected_b41_relative_descendant_attribute_presence() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="/">
        <xsl:for-each select="r/group"><xsl:apply-templates select="ARMS"/>!<xsl:value-of select="name()"/></xsl:for-each>
        </xsl:template><xsl:template match="*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template>

    </xsl:stylesheet>"#;
    let source = input(
        "<r xmlns:p='urn:p'><outside flag='x'/><group flag='self'><a flag=''/><b p:flag='x'/><c><d flag='v'/></c></group></r>",
    );
    let xml = sheet.replace("ARMS", ".//*[@flag]");
    let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
    controls(&program, &source, "1/2:a;2/2:d;!group");
    controls(&program, &input("<r><group/></r>"), "!group");

    for excluded in [
        xml.replace("1.0", "2.0"),
        xml.replace("apply-templates select", "apply-templates mode='m' select"),
        xml.replace(
            r#""/>!"#,
            r#""><xsl:sort select="."/></xsl:apply-templates>!"#,
        ),
        xml.replace("@flag", "@p:flag"),
        xml.replace("@flag", "@*"),
        xml.replace("@flag", "@flag][1"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn descendant_name_element_uses_only_the_direct_iteration_focus() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:for-each select="//item">
        <xsl:element name="{name()}">text</xsl:element>
        </xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let source =
        input("<r xmlns:p='urn:p'><item><item/></item><p:item/><group><item/></group></r>");
    for text in ["", "text"] {
        let xml = sheet.replace(">text<", &format!(">{text}<"));
        let expected = format!("<out>{}</out>", format!("<item>{text}</item>").repeat(3));
        let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
        controls(&program, &source, &expected);
        controls(
            &program,
            &input("<r><item xmlns='urn:other'/></r>"),
            "<out></out>",
        );
        let ordinary = compiler_program(&xml, false);
        assert_eq!(
            execute(
                &ordinary,
                &source,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    for (old, new) in [
        ("//item", "r/item"),
        ("//item", "r/@item"),
        ("//item", ".//item"),
        ("{name()}", "{name(.)}"),
        ("<xsl:element ", "<xsl:element namespace='urn:other' "),
        ("<xsl:element ", "<xsl:sort/><xsl:element "),
        (">text<", "><xsl:text>value</xsl:text><"),
        ("1.0", "2.0"),
    ] {
        let xml = sheet.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}

#[test]
fn middle_position_uses_the_current_dispatch_size() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="group">[<xsl:apply-templates select="v"/>]</xsl:template>
        <xsl:template match="v"><xsl:choose>
            <xsl:when test="position()=1">F</xsl:when>
            <xsl:when test="position()=last()">L</xsl:when>
            <xsl:when test="position()=ceiling(last() div 2)">M</xsl:when>
            <xsl:otherwise>.</xsl:otherwise>
        </xsl:choose></xsl:template>
    </xsl:stylesheet>"#;
    let source = input(
        "<r><group/><group><v/></group><group><v/><v/></group><group><v/><skip/><v/><v/></group><group><v/><v/><v/><v/></group><group><v/><v/><v/><v/><v/></group></r>",
    );
    let test = "position()=ceiling(last() div 2)";
    for profile in [true, false] {
        controls(
            &compiler_program(sheet, profile),
            &source,
            "[][F][FL][FML][FM.L][F.M.L]",
        );
        let first_middle = sheet
            .replace("position()=1", "position() = ceiling(last() div 2)")
            .replace(test, "position()=1");
        controls(
            &compiler_program(&first_middle, profile),
            &source,
            "[][F][FL][MFL][MF.L][M.F.L]",
        );
    }
    for other in [
        "position()!=ceiling(last() div 2)",
        "position()=ceiling(last() div 3)",
        "position()=ceiling(last() div2)",
        "ceiling(last() div 2)=position()",
        "position()=last() div 2",
    ] {
        let xml = sheet.replace(test, other);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}
