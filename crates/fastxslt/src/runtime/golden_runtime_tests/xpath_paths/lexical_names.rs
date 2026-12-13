use super::{
    FailureCategory, ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn context_node_name_uses_the_retained_source_lexical_prefix() {
    const SOURCE: &str = "urn:fastxslt:name-context:source";
    const STYLESHEET: &str = "urn:fastxslt:name-context:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:example"><p:item/></doc>"#.to_vec(),
        )
        .expect("admit namespaced source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example"><xsl:template match="/"><xsl:apply-templates/></xsl:template><xsl:template match="doc"><xsl:apply-templates select="*"/></xsl:template><xsl:template match="p:item"><out><xsl:value-of select="name(.)"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile exact name operation");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("namespaced-name", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute lexical node name");
    assert_eq!(
        results.by_request["namespaced-name"].serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><out xmlns:p=\"urn:example\">p:item</out>"
    );
}

#[test]
fn local_context_name_variables_preserve_source_prefixes() {
    const SOURCE: &str = "urn:fastxslt:local-context-name:source";
    const STYLESHEET: &str = "urn:fastxslt:local-context-name:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:template match="/"><xsl:apply-templates select="p:doc"/></xsl:template>
      <xsl:template match="p:doc"><xsl:variable name="named" select="name(.)"/><out><xsl:value-of select="$named"/><xsl:if test="name()='p:doc'"><hit/></xsl:if><xsl:if test="name(.)='doc'"><bad/></xsl:if><xsl:if test="name(.)!='doc'"><different/></xsl:if><xsl:if test=".!='content'"><nonempty/></xsl:if></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br#"<p:doc xmlns:p="urn:example"/>"#.to_vec())
        .expect("admit local-context-name source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit local-context-name stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile local context-name variable");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("local-context-name", "result", SOURCE))
        .expect("admit local-context-name request");
    let results =
        execute_transform_set(builder.seal()).expect("execute local context-name variable");
    assert_eq!(
        results.by_request["local-context-name"].serialized,
        r#"<out xmlns:p="urn:example">p:doc<hit></hit><different></different><nonempty></nonempty></out>"#
    );
}

#[test]
fn node_name_path_returns_retained_element_and_attribute_lexical_names() {
    const SOURCE: &str = "urn:fastxslt:name-path:source";
    const STYLESHEET: &str = "urn:fastxslt:name-path:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:example"><p:item p:code="x"/></doc>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:value-of select="name(doc/p:item)"/>|<xsl:value-of select="name(doc/p:item/@p:code)"/>|<xsl:value-of select="name(doc/missing)"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile node-name paths");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("name-path", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute node-name paths");

    assert_eq!(
        results.by_request["name-path"].serialized,
        "<out xmlns:p=\"urn:example\">p:item|p:code|</out>"
    );
}

#[test]
fn node_name_path_rejects_more_than_one_node() {
    const SOURCE: &str = "urn:fastxslt:name-path-many:source";
    const STYLESHEET: &str = "urn:fastxslt:name-path-many:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><item/><item/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:value-of select="name(doc/item)"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile node-name path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("name-path-many", "result", SOURCE))
        .expect("admit request");

    let failure = execute_transform_set(builder.seal()).expect_err("cardinality must be enforced");

    assert_eq!(failure.code, "XPTY0004");
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn parent_name_value_uses_the_typed_singleton_parent_path() {
    const SOURCE: &str = "urn:fastxslt:parent-name-value:source";
    const STYLESHEET: &str = "urn:fastxslt:parent-name-value:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><group><item/></group></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:apply-templates select="doc/group/item"/></xsl:template><xsl:template match="item"><out><xsl:value-of select="name(..)"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile parent name operation");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("parent-name-value", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute parent name operation");
    assert_eq!(
        results.by_request["parent-name-value"].serialized,
        "<out>group</out>"
    );
}

#[test]
fn unqualified_name_comparison_does_not_match_a_namespaced_parent() {
    const SOURCE: &str = "urn:fastxslt:parent-name:source";
    const STYLESHEET: &str = "urn:fastxslt:parent-name:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<outer xmlns:p="urn:example"><item/><p:holder><p:item/></p:holder></outer>"#
                .to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="2.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="outer/item"/><xsl:apply-templates select="outer/*/*"/></out></xsl:template><xsl:template match="*"><xsl:if test="name(..)='outer'"><hit/></xsl:if><xsl:if test="name(..)='holder'"><bad/></xsl:if></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile parent-name tests");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("parent-name", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute parent-name tests");
    assert_eq!(
        results.by_request["parent-name"].serialized,
        "<out><hit></hit></out>"
    );
}
