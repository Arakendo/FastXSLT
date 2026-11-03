//! Attribute-origin path composition through shared navigation, not construction.
use super::*;

#[test]
fn selected_b21_attribute_parent_ancestor() {
    let source = input(
        "<r><group><m a='1' b='2' xmlns:p='urn:p' p:c='3'><child/></m><only xmlns:p='urn:p' p:a='v'/><empty xmlns:p='urn:p'/></group></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected, only_expected) in [
            ("@*/parent::*", "1/1:m;|m", "1/1:only;|only"),
            (
                "@*/ancestor::*",
                "1/3:r;2/3:group;3/3:m;|m",
                "1/3:r;2/3:group;3/3:only;|only",
            ),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/group/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            for (focus, expected) in [
                ("r/group/m", expected),
                ("r/group/only", only_expected),
                ("r/group/empty", "|empty"),
                ("//m/@a", "|a"),
            ] {
                controls(
                    &selected(&[(PRINCIPAL, &xml.replace("r/group/m", focus))]).unwrap(),
                    &source,
                    expected,
                );
            }
            let root = xml
                .replace("<xsl:for-each select=\"r/group/m\">", "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            for excluded in [
                "@*/parent::*[1]",
                "@*/ancestor::r",
                "@*/ancestor::*/child::*",
                "@*/parent::node()",
                "@a/parent::*",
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
fn selected_b21_attribute_empty_axes() {
    let source = input(
        "<r><before/><m a='x' b='y' xmlns:p='urn:p' p:c='z'>text<!--c--><?p v?><child/></m><after/><empty xmlns:p='urn:p'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for selection in [
            "@*/child::*",
            "@*/descendant::node()",
            "@*/preceding-sibling::node()",
            "@*/following-sibling::*",
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="node()" mode="visit">wrong</xsl:template></xsl:stylesheet>"#
            );
            for (focus, expected) in [("r/m", "|m"), ("r/empty", "|empty"), ("//m/@a", "|a")] {
                controls(
                    &selected(&[(PRINCIPAL, &xml.replace("r/m", focus))]).unwrap(),
                    &source,
                    expected,
                );
            }
            let root = xml
                .replace("<xsl:for-each select=\"r/m\">", "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            for excluded in [
                "@*/child::node()",
                "@*/descendant::*",
                "@*/following::*",
                "@*/preceding::*",
                "@*/child::*[1]",
                "@*/following-sibling::*/parent::*",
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
