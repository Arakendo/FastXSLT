use super::*;

fn style(select: &str, caller: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="xml" omit-xml-declaration="yes"/>
      <xsl:template match="/">{caller}</xsl:template>
      <xsl:template match="r"><xsl:copy-of select="{select}"/></xsl:template>
    </xsl:stylesheet>"#
    )
}

fn input(xml: &str) -> Document {
    Document::from_parsed(
        parse_document(
            "urn:union",
            xml.as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn wildcard_union_orders_attributes_before_elements_and_recovers_by_caller() {
    let source = input("<r k='é'>skip<a>A</a><!--skip--><b/></r>");
    for select in ["*|@*", "@* | *"] {
        for (caller, expected) in [
            (
                "<out><xsl:apply-templates/></out>",
                r#"<out k="é"><a>A</a><b></b></out>"#,
            ),
            ("<xsl:apply-templates/>", "<a>A</a><b></b>"),
            (
                "<out>first<xsl:apply-templates/></out>",
                "<out>first<a>A</a><b></b></out>",
            ),
        ] {
            let compiled = selected(&[(PRINCIPAL, &style(select, caller))]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "copy", &mut measured).unwrap(),
                expected
            );
            let nodes = measured.consumed(WorkDomain::ResultNode);
            let bytes = measured.consumed(WorkDomain::ResultTextByte);
            assert!(bytes >= 3);
            for (n, b) in [(nodes - 1, bytes), (nodes, bytes - 1), (nodes, bytes)] {
                let mut bounded = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        result_nodes: n,
                        result_text_bytes: b,
                        ..WorkLimits::unbounded()
                    },
                );
                let actual = execute(&compiled, &source, "bounded", &mut bounded);
                if n == nodes && b == bytes {
                    assert_eq!(actual.unwrap(), expected);
                } else {
                    assert!(actual.unwrap_err().contains("FXCT0002"));
                }
            }
            let mut cancel =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 1);
            assert!(
                execute(&compiled, &source, "cancel", &mut cancel)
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
    }
}

#[test]
fn wildcard_union_keeps_namespace_fixup_and_excludes_adjacent_shapes() {
    let xml = style("*|@*", "<out><xsl:apply-templates/></out>");
    let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
    let source = input("<r xmlns:p='urn:p' p:k='雪'/>");
    assert_eq!(
        execute(
            &compiled,
            &source,
            "namespace",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        r#"<out xmlns:ns0="urn:p" ns0:k="雪"></out>"#
    );
    for changed in [
        xml.replace("1.0", "2.0"),
        xml.replace("*|@*", "*|@id"),
        xml.replace("*|@*", "*|@*|text()"),
        xml.replace("<xsl:copy-of", "before<xsl:copy-of"),
        xml.replace(r#"match="r""#, r#"match="r" name="also""#),
    ] {
        let failure = selected(&[(PRINCIPAL, &changed)]).unwrap_err();
        assert_eq!(failure.code, "FXAR0031");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
    assert_eq!(program("1.0", "*|@*", false).unwrap_err().code, "FXAR0031");
}
