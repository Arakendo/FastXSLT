use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn value_of_resolves_simple_qualified_element_and_attribute_paths() {
    const SOURCE: &str = "urn:fastxslt:qualified-value:source";
    const STYLESHEET: &str = "urn:fastxslt:qualified-value:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:example" xml:lang="en"><p:item p:code="selected">value</p:item></doc>"#
                .to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:value-of select="doc/p:item"/>|<xsl:value-of select="doc/p:item/@p:code"/>|<xsl:value-of select="doc/@xml:lang"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile qualified value paths");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("qualified-value", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute qualified value paths");

    assert_eq!(
        results.by_request["qualified-value"].serialized,
        "<out xmlns:p=\"urn:example\">value|selected|en</out>"
    );
}

#[test]
fn for_each_and_apply_templates_resolve_simple_qualified_paths() {
    const SOURCE: &str = "urn:fastxslt:qualified-selection:source";
    const STYLESHEET: &str = "urn:fastxslt:qualified-selection:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:example"><p:item>A</p:item><p:item>B</p:item></doc>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/p:item"><each><xsl:value-of select="."/></each></xsl:for-each><xsl:apply-templates select="doc/p:item"/></out></xsl:template><xsl:template match="p:item"><applied><xsl:value-of select="."/></applied></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile qualified node selections");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("qualified-selection", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute qualified selections");

    assert_eq!(
        results.by_request["qualified-selection"].serialized,
        "<out xmlns:p=\"urn:example\"><each>A</each><each>B</each><applied>A</applied><applied>B</applied></out>"
    );
}

#[test]
fn xslt10_default_result_namespace_does_not_change_qualified_path_names() {
    const SOURCE: &str = "urn:fastxslt:qualified-default-result:source";
    const STYLESHEET: &str = "urn:fastxslt:qualified-default-result:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<bookstore xmlns:p="urn:book"><p:book>A</p:book></bookstore>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:book" xmlns="urn:result"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="bookstore/p:book"/></out></xsl:template><xsl:template match="/bookstore/p:book"><selected><xsl:value-of select="."/></selected></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("default result namespaces must not alter XPath 1.0 names");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("qualified-default-result", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute qualified selection");

    assert_eq!(
        results.by_request["qualified-default-result"].serialized,
        "<out xmlns:p=\"urn:book\" xmlns=\"urn:result\"><selected>A</selected></out>"
    );
}
