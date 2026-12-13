use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn temporary_copy_is_shallow_and_executes_its_compiled_attributes_and_body() {
    const SOURCE: &str = "urn:fastxslt:temporary-copy:source";
    const STYLESHEET: &str = "urn:fastxslt:temporary-copy:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="temporary"><outer><inner><lost/></inner></outer></xsl:variable>
        <xsl:template match="/"><xsl:apply-templates select="$temporary/outer" mode="temporary"/></xsl:template>
        <xsl:template match="outer" mode="temporary"><xsl:copy><xsl:attribute name="marker">kept</xsl:attribute><xsl:apply-templates mode="temporary"/></xsl:copy></xsl:template>
        <xsl:template match="inner" mode="temporary"><xsl:copy/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit temporary-copy stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile temporary xsl:copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("temporary-copy", "result", SOURCE))
        .expect("admit temporary-copy request");

    let results = execute_transform_set(builder.seal()).expect("execute temporary xsl:copy");

    assert_eq!(
        results.by_request["temporary-copy"].serialized,
        "<outer marker=\"kept\"><inner></inner></outer>"
    );
}

#[test]
fn isolated_descendant_copies_retain_required_namespace_bindings() {
    const SOURCE: &str = "urn:fastxslt:namespace-fixup:source";
    const STYLESHEET: &str = "urn:fastxslt:namespace-fixup:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<root xmlns:p="urn:example"><p:item/></root>"#.to_vec(),
        )
        .expect("admit namespaced descendant source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example" exclude-result-prefixes="p"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><xsl:apply-templates/></xsl:template><xsl:template match="root"><out xsl:xpath-default-namespace="urn:example"><xsl:apply-templates select="item"/></out></xsl:template><xsl:template match="p:item"><deep><xsl:copy-of select="."/></deep><shallow><xsl:copy/></shallow></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit namespace-copy stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile namespace copies");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("namespace-fixup", "result", SOURCE))
        .expect("admit namespace-copy request");

    let results = execute_transform_set(builder.seal()).expect("execute namespace copies");

    assert_eq!(
        results.by_request["namespace-fixup"].serialized,
        "<out><deep><p:item xmlns:p=\"urn:example\"></p:item></deep><shallow><p:item xmlns:p=\"urn:example\"></p:item></shallow></out>"
    );
}

#[test]
fn xsl_copy_preserves_a_source_comment_as_the_current_node() {
    const SOURCE: &str = "urn:fastxslt:copy-comment:source";
    const STYLESHEET: &str = "urn:fastxslt:copy-comment:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><!--first--><!--second--></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="//comment()"><xsl:copy/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile comment copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("copy-comment", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute comment copy");

    assert_eq!(
        results.by_request["copy-comment"].serialized,
        "<out><!--first--><!--second--></out>"
    );
}
