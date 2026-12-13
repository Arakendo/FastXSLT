use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_global_static_tree_preserves_mixed_top_level_nodes() {
    const SOURCE: &str = "urn:fastxslt:global-mixed-tree:source";
    const STYLESHEET: &str = "urn:fastxslt:global-mixed-tree:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="tree"><first>one</first>|middle|<last>three</last></xsl:variable><xsl:template match="/"><out><xsl:copy-of select="$tree"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<unused/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile mixed global tree");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-mixed-tree", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute mixed global tree");

    assert_eq!(
        results.by_request["global-mixed-tree"].serialized,
        "<out><first>one</first>|middle|<last>three</last></out>"
    );
}

#[test]
fn xslt10_global_constructed_tree_preserves_comments_and_repeats_static_for_each_text() {
    const SOURCE: &str = "urn:fastxslt:global-constructed-kinds:source";
    const STYLESHEET: &str = "urn:fastxslt:global-constructed-kinds:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="tree"><root><xsl:comment>kept</xsl:comment><items><xsl:for-each select="doc/author">Chunk</xsl:for-each></items></root></xsl:variable><xsl:template match="/"><xsl:copy-of select="$tree"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><author/><author/><author/></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile source-dependent constructed node kinds");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("constructed-kinds", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute constructed node kinds");

    assert_eq!(
        results.by_request["constructed-kinds"].serialized,
        "<root><!--kept--><items>ChunkChunkChunk</items></root>"
    );
}
