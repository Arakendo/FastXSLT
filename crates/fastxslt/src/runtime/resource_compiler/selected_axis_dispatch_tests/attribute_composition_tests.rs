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
                "@*/ancestor-or-self::*",
                "1/3:r;2/3:group;3/3:m;|m",
                "1/3:r;2/3:group;3/3:only;|only",
            ),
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
                "@*/ancestor-or-self::node()",
                "@*/ancestor-or-self::*[1]",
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
                "@*/following::*[1]",
                "@*/preceding::*[1]",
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

#[test]
fn selected_b22_attribute_document_order_axes() {
    let source = input(
        "<r><before><nested/></before><m a='1' b='2' xmlns:q='urn:q' q:c='3'>text<!--c--><child/><child2 xmlns='urn:n'/></m><after/><empty xmlns:q='urn:q'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            (
                "@*/following::*",
                "1/4:child;2/4:child2;3/4:after;4/4:empty;|m",
            ),
            ("@*/preceding::*", "1/2:before;2/2:nested;|m"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            for (focus, empty) in [("r/empty", "|empty"), ("//m/@a", "|a")] {
                controls(
                    &selected(&[(PRINCIPAL, &xml.replace("r/m", focus))]).unwrap(),
                    &source,
                    empty,
                );
            }
            let root = xml
                .replace("<xsl:for-each select=\"r/m\">", "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            for excluded in [
                "@*/following::*[1]",
                "@*/preceding::node()",
                "@*/following::child",
                "@*/preceding::*/parent::*",
                "@a/following::*",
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
fn selected_b23_attribute_following_kinds() {
    let source = input(
        "<r>before<!--before--><?p before?><m a='1' b='2' xmlns:q='urn:q' q:c='3'>inside<!--inside--><?p inside?><x>nested<!--nested--><?q nested?></x></m>after<!--after--><?p after?><empty xmlns:q='urn:q'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for kind in ["comment()", "text()", "processing-instruction()"] {
            let selection = format!("@*/following::{kind}");
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="{kind}" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(
                &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                &source,
                "1/3:inside;2/3:nested;3/3:after;|m",
            );
            for (focus, expected) in [("r/empty", "|empty"), ("//m/@a", "|a")] {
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
                "@*/following::node()",
                "@*/following::comment()[1]",
                "@*/following::processing-instruction('p')",
                "@*/preceding::text()",
            ] {
                let error =
                    selected(&[(PRINCIPAL, &xml.replace(&selection, excluded))]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
                assert_eq!(error.location.unwrap().resource, PRINCIPAL);
            }
        }
    }
}
