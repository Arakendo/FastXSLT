//! Bounded longer indexed navigation compositions using shared path semantics.
use super::*;

#[test]
fn selected_b22_indexed_sibling_chains() {
    let source = input(
        "<r><n0/><n1/><n2/>text<!--c--><n3/><n4/><n5/><n6/><n7 xmlns='urn:n7'/><n8/><n9/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, name) in [
            (
                "preceding-sibling::*[2]/following-sibling::*[4]/preceding-sibling::*[5]/following-sibling::*[4]/following-sibling::*[2]",
                "n7",
            ),
            (
                "following-sibling::*[2]/preceding-sibling::*[4]/following-sibling::*[5]/preceding-sibling::*[4]/preceding-sibling::*[2]",
                "n1",
            ),
            (
                "following-sibling::*[1]/following-sibling::*[1]/following-sibling::*[1]",
                "n7",
            ),
            (
                "preceding-sibling::*[1]/preceding-sibling::*[1]/preceding-sibling::*[1]",
                "n1",
            ),
            (
                "following-sibling::*[1]/preceding-sibling::*[1]/following-sibling::*[1]/preceding-sibling::*[1]/following-sibling::*[1]/preceding-sibling::*[1]/following-sibling::*[1]/preceding-sibling::*[1]",
                "n4",
            ),
            (
                "following-sibling::*[0]/preceding-sibling::*[1]/following-sibling::*[1]",
                "",
            ),
            (
                "following-sibling::*[1]/preceding-sibling::*[99]/following-sibling::*[1]",
                "",
            ),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n4"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            let expected = if name.is_empty() {
                "|n4".to_string()
            } else {
                format!("1/1:{name};|n4")
            };
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, &expected);
            for excluded in [
                "following-sibling::*[1]/parent::*[1]/following-sibling::*[1]".to_string(),
                "following-sibling::*[1]/preceding-sibling::*/following-sibling::*[1]".to_string(),
                std::iter::repeat_n("following-sibling::*[1]", 9)
                    .collect::<Vec<_>>()
                    .join("/"),
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(selection, &excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b22_following_parent_child() {
    let source = input("<r><m/><a><b/><c xmlns='urn:c'/></a><d/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (n, m, name) in [
            (1, 1, "m"),
            (1, 2, "a"),
            (2, 1, "b"),
            (2, 2, "c"),
            (3, 1, "b"),
            (4, 2, "a"),
            (0, 1, ""),
            (99, 1, ""),
            (1, 0, ""),
            (2, 3, ""),
        ] {
            let selection = format!("following::*[{n}]/../*[{m}]");
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            let expected = if name.is_empty() {
                "|m".to_string()
            } else {
                format!("1/1:{name};|m")
            };
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, &expected);
            let root = xml
                .replace("<xsl:for-each select=\"r/m\">", "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            for excluded in [
                "preceding::*[2]/../*[1]",
                "following::*[1]/../*",
                "following::*[1]/parent::*/child::*[1]",
                "following::*[1]/../*[1]/a",
                "following::*[1]/../*[-1]",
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

#[test]
fn selected_b22_preceding_parent_following() {
    let source = input("<r><m/><a><b/><c/></a><d k='v'/><e xmlns='urn:e'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (n, prefix) in [
            (0, ""),
            (1, "1/2:d;2/2:e;"),
            (2, "1/2:d;2/2:e;"),
            (3, ""),
            (4, ""),
            (99, ""),
        ] {
            let selection = format!("preceding::*[{n}]/../following::*");
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/d"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(
                &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                &source,
                &format!("{prefix}|d"),
            );
            controls(
                &selected(&[(PRINCIPAL, &xml.replace("r/d", "//d/@k"))]).unwrap(),
                &source,
                &format!("{prefix}|k"),
            );
            let root = xml
                .replace("<xsl:for-each select=\"r/d\">", "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            for excluded in [
                "preceding::*[2]/../following::*[1]",
                "preceding::*[2]/../following::d",
                "preceding::*[2]/parent::*/following::*",
                "following::*[2]/../following::*",
                "preceding::*[-1]/../following::*",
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
