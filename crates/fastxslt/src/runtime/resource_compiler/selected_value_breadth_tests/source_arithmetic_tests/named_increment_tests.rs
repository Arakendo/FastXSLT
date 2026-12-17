use super::super::source_numbers::input;
use super::*;

const CALL: &str = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="/"><xsl:variable name="v" select="'initial'"/>
<xsl:call-template name="sink"><xsl:with-param name="n" select="$v + 1"/></xsl:call-template>
</xsl:template>
<xsl:template name="sink"><xsl:param name="n"/><xsl:value-of select="$n"/></xsl:template>
</xsl:stylesheet>"#;

#[test]
fn named_increment_keeps_legacy_binary64_and_lexical_bounds() {
    let source = input("<r/>");
    for (value, expected) in [
        ("2", Some("3")),
        ("9007199254740992", Some("9007199254740992")),
        ("+2", Some("NaN")),
        ("&#160;2", Some("NaN")),
        ("bad", None),
        ("Infinity", None),
        ("", None),
    ] {
        let xml = CALL.replace("initial", value);
        let ordinary = compile_stylesheet(&input(&xml)).unwrap();
        for compiled in [ordinary, selected(&[(PRINCIPAL, &xml)]).unwrap()] {
            let actual = execute(
                &compiled,
                &source,
                "increment",
                &mut InvocationControl::unbounded(),
            );
            if let Some(text) = expected {
                assert_eq!(actual.unwrap(), text, "{value}");
            } else {
                assert!(actual.unwrap_err().contains("FXRT1022"), "{value}");
            }
        }
    }
}

#[test]
fn named_increment_preserves_numeric_proximity_and_call_controls() {
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="/"><xsl:apply-templates select="r/e"/></xsl:template>
    <xsl:template match="e"><xsl:variable name="count" select="count(preceding::text())"/>
    <xsl:call-template name="loop"><xsl:with-param name="i" select="1"/><xsl:with-param name="end" select="$count"/></xsl:call-template></xsl:template>
    <xsl:template name="loop"><xsl:param name="i"/><xsl:param name="end"/>
    <xsl:value-of select="preceding::text()[$i]"/>
    <xsl:if test="$i &lt; $end"><xsl:call-template name="loop">
      <xsl:with-param name="i" select="$i + 1"/><xsl:with-param name="end" select="$end"/>
    </xsl:call-template></xsl:if></xsl:template></xsl:stylesheet>"#;
    let source = input("<r>A<b>B</b>C<e/></r>");
    for expression in ["$i+1", "$i + 1", "$i&#x9;+&#xA;1"] {
        let style = xml.replace("$i + 1", expression);
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        measured_controls(
            &compiled,
            &source,
            "CBA",
            &[
                WorkDomain::XPathOperation,
                WorkDomain::XsltInstruction,
                WorkDomain::XPathNodeVisit,
            ],
        );
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathOperation, 3);
        assert!(
            execute(&compiled, &source, "cancel", &mut cancelled)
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
            "CBA"
        );
    }
}

#[test]
fn named_increment_requires_legacy_local_and_literal_unit() {
    let dormant = CALL
        .replace(
            "<xsl:call-template",
            r#"<xsl:if test="false()"><xsl:call-template"#,
        )
        .replace("</xsl:call-template>", "</xsl:call-template></xsl:if>");
    let missing = dormant.replace("$v + 1", "$missing + 1");
    let failure = selected(&[(PRINCIPAL, &missing)]).unwrap_err();
    assert_eq!(failure.code, "XPST0008");
    assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    for style in [
        CALL.replace("1.0", "2.0"),
        CALL.replace("$v + 1", "$v + 2"),
        CALL.replace("$v + 1", "$v + 1 + 1"),
        CALL.replace("$v + 1", "$v&#160;+ 1"),
        CALL.replace("$v + 1", "$v - 1"),
        CALL.replace("$v + 1", "1 + $v"),
        CALL.replace(r#"<xsl:template match="/">"#, "").replace(
            "<xsl:call-template",
            r#"<xsl:template match="/"><xsl:call-template"#,
        ),
        CALL.replace(
            r#"call-template name="sink""#,
            r#"apply-templates select="r""#,
        )
        .replace("</xsl:call-template>", "</xsl:apply-templates>"),
    ] {
        let failure = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(failure.code, "FXAR0031", "{style}");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}
