use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_source_valued_global_tree_honors_constructor_xml_space() {
    const SOURCE: &str = "urn:fastxslt:global-constructed-space:source";
    const STYLESHEET: &str = "urn:fastxslt:global-constructed-space:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            b"<xsl:stylesheet version=\"1.0\" xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\"><xsl:output method=\"xml\" omit-xml-declaration=\"yes\"/><xsl:variable name=\"preserved\" xml:space=\"preserve\"> <root> <xsl:value-of select=\"doc/value\"/> </root> </xsl:variable><xsl:variable name=\"defaulted\" xml:space=\"default\"> <root> <xsl:value-of select=\"doc/value\"/> </root> </xsl:variable><xsl:template match=\"/\"><out><xsl:copy-of select=\"$preserved\"/><xsl:copy-of select=\"$defaulted\"/></out></xsl:template></xsl:stylesheet>".to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><value>dynamic</value></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile xml:space constructors");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xml-space", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute xml:space constructors");

    assert_eq!(
        results.by_request["xml-space"].serialized,
        "<out> <root> dynamic </root> <root>dynamic</root></out>"
    );
}

#[test]
fn modern_global_constructor_merges_comment_separated_whitespace() {
    const SOURCE: &str = "urn:fastxslt:global-text-space:source";
    const STYLESHEET: &str = "urn:fastxslt:global-text-space:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
  <xsl:output method="xml" omit-xml-declaration="yes"/>
  <xsl:variable name="defaulted">
    <!-- split stylesheet text nodes -->//AAA/CCC/text()<!-- split stylesheet text nodes -->
  </xsl:variable>
  <xsl:variable name="preserved" xml:space="preserve">
    <!-- split stylesheet text nodes -->kept<!-- split stylesheet text nodes -->
  </xsl:variable>
  <xsl:template match="/"><out><xsl:value-of select="$defaulted"/>|<xsl:value-of select="$preserved"/></out></xsl:template>
</xsl:stylesheet>"#
                .to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<unused/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile text-only globals");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-text-space", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute text-only globals");

    assert_eq!(
        results.by_request["global-text-space"].serialized,
        "<out>\n    //AAA/CCC/text()\n  |\n    kept\n  </out>"
    );
}

#[test]
fn xslt10_static_global_tree_preserves_explicit_text_in_document_order() {
    const SOURCE: &str = "urn:fastxslt:global-explicit-text:source";
    const STYLESHEET: &str = "urn:fastxslt:global-explicit-text:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="tree"><root><xsl:text> before </xsl:text><item/><xsl:text> after </xsl:text></root></xsl:variable><xsl:template match="/"><xsl:copy-of select="$tree"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<unused/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile explicit global text");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-explicit-text", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute explicit global text");

    assert_eq!(
        results.by_request["global-explicit-text"].serialized,
        "<root> before <item></item> after </root>"
    );
}
