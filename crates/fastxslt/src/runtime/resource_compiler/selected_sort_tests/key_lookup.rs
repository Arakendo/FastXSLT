use super::*;

#[test]
fn selected_b41_key_and_child_numeric_pair() {
    let source=Document::from_parsed(parse_document("urn:lookup",br#"<r>
      <table><entry><code>a</code><rank>10</rank><rank>1</rank></entry><entry><code>b</code><rank>2</rank></entry></table>
      <item id="A"><group>a</group><day>1</day></item>
      <item id="B"><group>b</group><day>12</day></item>
      <item id="C"><group>b</group><day>3</day></item>
      <item id="D"><group>b</group><day>3</day></item>
      <item id="E"><group>missing</group><day>1</day></item>
    </r>"#,super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    let keys = r#"<xsl:sort select="key('k',group)" data-type="number"/><xsl:sort select="day" data-type="number"/>"#;
    let value = r#"<xsl:value-of select="@id"/>"#;
    for instruction in [
        format!(r#"<xsl:for-each select="item">{keys}{value}</xsl:for-each>"#),
        format!(r#"<xsl:apply-templates select="item">{keys}</xsl:apply-templates>"#),
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
          <xsl:output method="text"/><xsl:key name="k" match="table/entry/rank" use="../code"/>
          <xsl:template match="r">{instruction}</xsl:template>
          <xsl:template match="item">{value}</xsl:template>
        </xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        sort_controls(&program, &source, "ECDBA");
        assert_eq!(
            execute(
                &program,
                &source,
                "uncached",
                &mut InvocationControl::unbounded().without_key_index_cache()
            )
            .unwrap(),
            "ECDBA"
        );
        let flat = sheet
            .replace("table/entry/rank", "entry")
            .replace("../code", "code");
        for excluded in [
            flat.replace("1.0", "2.0"),
            flat.replace("'k',group", "'k',@group"),
            flat.replace("'k',group", "'k',$group"),
            flat.replace("'k',group", "'k',group/name"),
            flat.replace("select=\"day\"", "select=\"@day\""),
            flat.replace("data-type=\"number\"", "data-type=\"text\""),
            flat.replace(keys, &format!("{keys}<xsl:sort/>")),
            flat.replace(
                keys,
                &format!("{keys}<xsl:sort select='day' data-type='number'/>"),
            ),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}
