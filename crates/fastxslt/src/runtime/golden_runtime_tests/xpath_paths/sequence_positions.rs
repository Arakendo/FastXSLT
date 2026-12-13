use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_source_node_variables_support_literal_and_last_positions() {
    const SOURCE: &str = "urn:fastxslt:variable-node-position:source";
    const STYLESHEET: &str = "urn:fastxslt:variable-node-position:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:variable name="nodes" select="doc/item/text()"/><out><first><xsl:value-of select="$nodes[1]"/></first><third><xsl:for-each select="$nodes[3]"><xsl:value-of select="."/></xsl:for-each></third><penultimate><xsl:value-of select="$nodes[last() - 1]"/></penultimate><last><xsl:for-each select="$nodes[last()]"><xsl:value-of select="."/></xsl:for-each></last></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item>a</item><item>b</item><item>c</item><item>d</item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("variable-node-position", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["variable-node-position"].serialized,
        "<out><first>a</first><third>c</third><penultimate>c</penultimate><last>d</last></out>"
    );
}

#[test]
fn xslt10_variable_union_positions_restore_document_order_and_remove_duplicates() {
    const SOURCE: &str = "urn:fastxslt:variable-union-position:source";
    const STYLESHEET: &str = "urn:fastxslt:variable-union-position:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:variable name="early" select="doc/item[1]"/><xsl:variable name="late" select="doc/item[3]"/><out><both><xsl:value-of select="$early and $late"/></both><first><xsl:for-each select="($late | $early | $early)[1]"><xsl:value-of select="."/></xsl:for-each></first><last><xsl:for-each select="($early | $late)[last()]"><xsl:value-of select="."/></xsl:for-each></last></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item>a</item><item>b</item><item>c</item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("variable-union-position", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["variable-union-position"].serialized,
        "<out><both>true</both><first>a</first><last>c</last></out>"
    );
}

#[test]
fn xslt10_parenthesized_descendant_paths_apply_outer_positions() {
    const SOURCE: &str = "urn:fastxslt:grouped-descendant-position:source";
    const STYLESHEET: &str = "urn:fastxslt:grouped-descendant-position:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="(chapter//footnote)[2]"><xsl:value-of select="."/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<chapter><section><footnote>hello</footnote><footnote>ahoy</footnote></section><section><footnote>goodbye</footnote></section></chapter>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("grouped-descendant-position", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["grouped-descendant-position"].serialized,
        "<out>ahoy</out>"
    );
}

#[test]
fn xslt10_grouped_path_filters_by_variable_before_navigating_suffix() {
    const SOURCE: &str = "urn:fastxslt:grouped-variable-position:source";
    const STYLESHEET: &str = "urn:fastxslt:grouped-variable-position:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:param name="position" select="2"/><xsl:template match="/"><out><xsl:value-of select="(catalog/item)[$position]/name"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<catalog><item><name>first</name></item><item><name>second</name></item></catalog>"
                .to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile grouped position path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("grouped-variable-position", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute grouped position path");

    assert_eq!(
        results.by_request["grouped-variable-position"].serialized,
        "<out>second</out>"
    );
}
