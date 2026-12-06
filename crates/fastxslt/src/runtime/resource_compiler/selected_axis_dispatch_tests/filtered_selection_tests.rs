//! Selected filter admission through shared iteration and dispatch semantics.
use super::*;

#[test]
fn selected_b23_child_attribute_equality() {
    let source = input(
        "<r xmlns:p='urn:p'><a k='yes'>one</a><a>missing</a><a k=''>empty</a><a k='no'>no</a><a p:k='yes'>wrong</a><a xmlns='urn:n' k='yes'>wrong</a><a k='yes'>two</a><a k='雪'>snow</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("a[@k='yes']", "1/2:one;2/2:two;|r"),
            ("a[@k=&quot;yes&quot;]", "1/2:one;2/2:two;|r"),
            ("a[@k='']", "1/1:empty;|r"),
            ("a[@k='absent']", "|r"),
            ("a[@k='雪']", "1/1:snow;|r"),
        ] {
            for dispatch in [false, true] {
                let body = r#"<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;"#;
                let instruction = if dispatch {
                    format!(r#"<xsl:apply-templates select="{selection}" mode="visit"/>"#)
                } else {
                    format!(r#"<xsl:for-each select="{selection}">{body}</xsl:for-each>"#)
                };
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">{instruction}|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit">{body}</xsl:template></xsl:stylesheet>"#
                );
                controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
                for excluded in [
                    "a[@k!='yes']",
                    "a[@p:k='yes']",
                    if dispatch {
                        "*[@p:k='yes']"
                    } else {
                        "*[@k='yes']"
                    },
                    "a[@k='yes'][1]",
                    "a[@k='yes']/b",
                    "a[@k=$v]",
                    "a[@k='yes' and @x]",
                ] {
                    let error =
                        selected(&[(PRINCIPAL, &xml.replace(selection, excluded))]).unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn wildcard_child_attribute_string_dispatch() {
    let source = input("<r><a cell='1'/><b cell='01'/><c/><d cell=''/><e cell='1'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (literal, expected) in [("'1'", "1/2:a;2/2:e;"), ("&quot;&quot;", "1/1:d;")] {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="*[@cell={literal}]" mode="v"/></xsl:for-each></xsl:template><xsl:template match="*" mode="v"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            controls(&compiled, &source, expected);
        }
    }
}
