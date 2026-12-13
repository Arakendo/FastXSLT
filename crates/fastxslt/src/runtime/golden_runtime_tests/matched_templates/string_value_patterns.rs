use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn exact_node_string_value_patterns_dispatch_source_and_temporary_nodes() {
    const SOURCE: &str = "urn:fastxslt:node-string-value-pattern:source";
    const STYLESHEET: &str = "urn:fastxslt:node-string-value-pattern:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="temporary"><letter>b</letter><letter>x</letter></xsl:variable>
        <xsl:template match="/"><out><xsl:apply-templates select="doc/node()"/><xsl:apply-templates select="$temporary/letter" mode="temporary"/><or><xsl:apply-templates select="doc/letter" mode="or"/></or><not><xsl:apply-templates select="doc/letter" mode="not"/></not><neq><xsl:apply-templates select="doc/letter" mode="neq"/></neq></out></xsl:template>
        <xsl:template match="text()[.='alpha']"><text/></xsl:template>
        <xsl:template match="comment()[.='note']"><comment/></xsl:template>
        <xsl:template match="processing-instruction('target')[.='junk']"><pi/></xsl:template>
        <xsl:template match="letter[.='b']"><element/></xsl:template>
        <xsl:template match="letter"/>
        <xsl:template match="letter[.='b']" mode="temporary"><temporary/></xsl:template>
        <xsl:template match="letter" mode="temporary"/>
        <xsl:template match="letter[.='b' or .='h']" mode="or"><hit/></xsl:template>
        <xsl:template match="letter" mode="or"/>
        <xsl:template match="letter[not(.='b')]" mode="not"><hit/></xsl:template>
        <xsl:template match="letter" mode="not"/>
        <xsl:template match="letter[.!='b']" mode="neq"><hit/></xsl:template>
        <xsl:template match="letter" mode="neq"/>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc>alpha<!--note--><?target junk?><letter>b</letter><letter>x</letter></doc>"
                .to_vec(),
        )
        .expect("admit node string-value source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit node string-value stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile node string-value match predicates");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("node-string-value", "result", SOURCE))
        .expect("admit node string-value request");

    let results =
        execute_transform_set(builder.seal()).expect("execute node string-value match predicates");
    assert_eq!(
        results.by_request["node-string-value"].serialized,
        "<out><text></text><comment></comment><pi></pi><element></element><temporary></temporary><or><hit></hit></or><not><hit></hit></not><neq><hit></hit></neq></out>"
    );
}

#[test]
fn text_contains_match_pattern_shares_source_and_temporary_semantics() {
    const SOURCE: &str = "urn:fastxslt:text-contains-pattern:source";
    const STYLESHEET: &str = "urn:fastxslt:text-contains-pattern:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:variable name="temporary"><item>has needle here</item><item>other</item></xsl:variable>
        <xsl:template match="/"><out><xsl:apply-templates select="doc/text()" mode="contains"/><xsl:apply-templates select="$temporary/item" mode="contains"/></out></xsl:template>
        <xsl:template match="text()[contains(., 'needle')]" mode="contains"><hit/></xsl:template>
        <xsl:template match="text()" mode="contains"/>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc>has needle here</doc>".to_vec())
        .expect("admit text-contains source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit text-contains stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile text-contains pattern");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("text-contains", "result", SOURCE))
        .expect("admit text-contains request");
    let results = execute_transform_set(builder.seal()).expect("execute text-contains pattern");
    assert_eq!(
        results.by_request["text-contains"].serialized,
        "<out><hit></hit><hit></hit></out>"
    );
}
