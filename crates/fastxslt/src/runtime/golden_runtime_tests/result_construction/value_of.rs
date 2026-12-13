use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_value_of_converts_a_node_set_from_its_first_node_in_document_order() {
    const SOURCE: &str = "urn:fastxslt:xslt10-value-of-many:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-value-of-many:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<doc><item>first</item><item>second</item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="doc/item"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile XSLT 1.0 conversion");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-value-of-many", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute XSLT 1.0 conversion");

    assert_eq!(
        results.by_request["xslt10-value-of-many"].serialized,
        "first"
    );
}

#[test]
fn modern_value_of_does_not_inherit_xslt10_first_node_conversion() {
    const SOURCE: &str = "urn:fastxslt:modern-value-of-many:source";
    const STYLESHEET: &str = "urn:fastxslt:modern-value-of-many:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<doc><item>first</item><item>second</item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="doc/item"/><xsl:text>|</xsl:text><xsl:value-of select="doc/item" separator="/"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile modern selection");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("modern-value-of-many", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute modern sequence join");

    assert_eq!(
        results.by_request["modern-value-of-many"].serialized,
        "first second|first/second"
    );
}
