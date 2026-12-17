//! Selected key iteration with a proven local source-node value.
use super::*;

const SHEET: &str = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
  <xsl:output method="text"/>
  <xsl:key name="byTitle" match="book" use="title"/>
  <xsl:template match="r">
    <xsl:variable name="titles" select="want"/>
    <xsl:for-each select="key('byTitle', $titles)">
      <xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="@id"/><xsl:text>;</xsl:text>
    </xsl:for-each>
    <xsl:value-of select="name()"/>
  </xsl:template>
</xsl:stylesheet>"#;

#[test]
fn local_key_values_use_all_nodes_and_restore_focus() {
    let source = super::super::source_numbers::input(
        "<r><want>B</want><want>A</want><want>B</want><book id='1'><title>A</title></book><book id='2'><title>B</title></book><book id='3'><title>A</title><title>B</title></book></r>",
    );
    for profile in [false, true] {
        let program = compiler_program(SHEET, profile);
        for (xml, expected) in [
            ("<r><book id='1'><title/></book></r>", "r"),
            (
                "<r><want/><book id='1'><title/></book><book id='2'/></r>",
                "1/1:1;r",
            ),
            (
                "<r><want>X</want><book id='1'><title>A</title></book></r>",
                "r",
            ),
        ] {
            check_key_iteration(
                &program,
                &super::super::source_numbers::input(xml),
                expected,
            );
        }
        check_key_iteration(&program, &source, "1/3:1;2/3:2;3/3:3;r");
        measured_controls(
            &program,
            &source,
            "1/3:1;2/3:2;3/3:3;r",
            &[WorkDomain::XdmStringValueNode],
        );
    }
}

#[test]
fn local_key_values_keep_policy_and_missing_key_diagnostics() {
    for other in [
        SHEET.replace("1.0", "2.0"),
        SHEET.replace("want", "'x'"),
        SHEET.replace("want", "want/a"),
        SHEET.replace("$titles", "$missing"),
        SHEET.replace("byTitle',", "p:byTitle',"),
        SHEET.replace(r#"$titles)">"#, r#"$titles)"><xsl:sort select="."/>"#),
        SHEET.replace(
            r#"<xsl:variable name="titles" select="want"/>"#,
            r#"<xsl:param name="titles"/>"#,
        ),
    ] {
        let error = selected(&[(PRINCIPAL, &other)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported);
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    let program = compiler_program(&SHEET.replace("'byTitle'", "'missing'"), true);
    let source = super::super::source_numbers::input("<r><want>A</want></r>");
    let error = execute(
        &program,
        &source,
        "missing-key",
        &mut InvocationControl::unbounded(),
    )
    .unwrap_err();
    assert!(
        error.contains("XTDE1260") && error.contains(PRINCIPAL) && error.contains("missing-key")
    );
}
