use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_local_concat_variable_can_reference_an_outer_binding() {
    const SOURCE: &str = "urn:fastxslt:local-concat-variable:source";
    const STYLESHEET: &str = "urn:fastxslt:local-concat-variable:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="value" select="'global'"/><xsl:template match="/"><xsl:variable name="result"><xsl:variable name="value" select="concat('local from ', $value)"/><xsl:value-of select="$value"/></xsl:variable><out><xsl:value-of select="$result"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile local concat variable");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("local-concat-variable", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute local concat variable");
    assert_eq!(
        results.by_request["local-concat-variable"].serialized,
        "<out>local from global</out>"
    );
}

#[test]
fn xslt10_contains_compares_two_typed_concat_operands() {
    const SOURCE: &str = "urn:fastxslt:concat-contains:source";
    const STYLESHEET: &str = "urn:fastxslt:concat-contains:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc>A</doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc"/></xsl:template><xsl:template match="doc"><xsl:value-of select="contains(concat(.,'BC'),concat('A','B','C'))"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile concat contains");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("concat-contains", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute concat contains");
    assert_eq!(results.by_request["concat-contains"].serialized, "true");
}

#[test]
fn xslt10_concat_explicitly_converts_a_source_node_variable_to_string() {
    const SOURCE: &str = "urn:fastxslt:concat-variable-string:source";
    const STYLESHEET: &str = "urn:fastxslt:concat-variable-string:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br"<doc><value>first</value><value>second</value></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:variable name="values" select="doc/value"/><xsl:value-of select="concat('value=', string($values))"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable string concat");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("concat-variable-string", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute variable string concat");
    assert_eq!(
        results.by_request["concat-variable-string"].serialized,
        "value=first"
    );
}

#[test]
fn xpath_concat_folds_bounded_static_atomic_arguments() {
    const SOURCE: &str = "urn:fastxslt:static-concat:source";
    const STYLESHEET: &str = "urn:fastxslt:static-concat:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="concat('a,b', false(), string(34), 'c')"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile static concat");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("static-concat", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute static concat");
    assert_eq!(
        results.by_request["static-concat"].serialized,
        "a,bfalse34c"
    );
}
