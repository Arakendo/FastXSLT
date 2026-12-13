use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_for_each_selects_qualified_descendants_from_the_stylesheet_document() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:ped="urn:ped" exclude-result-prefixes="ped"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="document('')//ped:test"><xsl:value-of select="."/></xsl:for-each></out></xsl:template><ped:test>selected</ped:test></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile stylesheet-document qualified descendant for-each");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("stylesheet-descendant", "result", SOURCE))
        .expect("admit stylesheet-descendant request");

    let results = execute_transform_set(builder.seal())
        .expect("execute stylesheet-document qualified descendant for-each");
    assert_eq!(
        results.by_request["stylesheet-descendant"].serialized,
        "<out>selected</out>"
    );
}

#[test]
fn xslt10_for_each_literal_document_named_child_uses_external_source_context() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:for-each select="document('extra.xml')/external"><foo><xsl:value-of select="value"/></foo></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            EXTRA,
            b"<external><value>sealed</value></external>".to_vec(),
        )
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile literal document-child for-each");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-child-for-each", "result", SOURCE))
        .expect("admit document-child request");

    let results =
        execute_transform_set(builder.seal()).expect("execute literal document-child for-each");
    assert_eq!(
        results.by_request["document-child-for-each"].serialized,
        "<foo>sealed</foo>"
    );
}
