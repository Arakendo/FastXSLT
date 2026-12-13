use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_outer_current_attribute_predicates_compose_with_sort_and_copy_of() {
    const STYLESHEET: &str = "urn:fastxslt:xslt10-outer-current-attribute:stylesheet";
    const SOURCE: &str = "urn:fastxslt:xslt10-outer-current-attribute:source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="doc"><out><xsl:for-each select="ref"><xsl:sort select="/doc/part[@id=current()/@refid]/@type"/><xsl:copy-of select="/doc/part[@id=current()/@refid]"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><ref refid='b'/><ref refid='a'/><part id='a' type='first'/><part id='b' type='second'/></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 outer-current attribute predicates");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-outer-current", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("execute XSLT 1.0 outer-current attribute predicates");

    assert_eq!(
        results.by_request["xslt10-outer-current"].serialized,
        "<out><part id=\"a\" type=\"first\"></part><part id=\"b\" type=\"second\"></part></out>"
    );
}

#[test]
fn xslt10_outer_current_compares_with_a_candidate_parent_child() {
    const STYLESHEET: &str = "urn:fastxslt:xslt10-outer-current-parent-child:stylesheet";
    const SOURCE: &str = "urn:fastxslt:xslt10-outer-current-parent-child:source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/selected"><xsl:value-of select="//product/name[../id=current()]"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><selected>b</selected><product><id>a</id><name>wrong</name></product><product><id>b</id><name>right</name></product></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 outer-current parent-child predicate");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-outer-current-child", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("execute XSLT 1.0 outer-current parent-child predicate");

    assert_eq!(
        results.by_request["xslt10-outer-current-child"].serialized,
        "<out>right</out>"
    );
}

#[test]
fn xslt10_outer_current_compares_with_each_candidate_string_value() {
    const STYLESHEET: &str = "urn:fastxslt:xslt10-outer-current-string:stylesheet";
    const SOURCE: &str = "urn:fastxslt:xslt10-outer-current-string:source";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/item[1]"><xsl:for-each select="../item[current()=.]"><hit><xsl:value-of select="."/></hit></xsl:for-each></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><item>same</item><item>different</item><item>same</item></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 outer-current string-value predicate");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-outer-current-string", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("execute XSLT 1.0 outer-current string-value predicate");

    assert_eq!(
        results.by_request["xslt10-outer-current-string"].serialized,
        "<out><hit>same</hit><hit>same</hit></out>"
    );
}
