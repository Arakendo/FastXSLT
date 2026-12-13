use super::{
    Document, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn xslt10_string_wraps_variable_numeric_expression() {
    let source = parse_document(
        "memory:string-variable-numeric.xml",
        br"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 3,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:string-variable-numeric.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="numerator" select="123"/><xsl:variable name="denominator" select="0"/><xsl:template match="/"><out><xsl:value-of select="string($numerator div $denominator)"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("wrapped variable numeric expression should compile");

    let result = execute_program(
        &program,
        &source,
        "string-variable-numeric-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("wrapped variable numeric expression should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "string-variable-numeric-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>Infinity</out>");
}

#[test]
fn xslt10_string_and_number_convert_variable_values() {
    const SOURCE: &str = "urn:fastxslt:xslt10-variable-conversion:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-variable-conversion:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:variable name="atomic" select="'7.5'"/>
        <xsl:variable name="empty"><xsl:value-of select="/doc/missing"/></xsl:variable>
        <xsl:variable name="temporary"><xsl:value-of select="/doc/value"/></xsl:variable>
        <xsl:template match="/"><xsl:variable name="nodes" select="doc/n"/><xsl:value-of select="string($atomic)"/>|<xsl:value-of select="number($atomic)"/>|<xsl:value-of select="string($empty)"/>|<xsl:value-of select="number($empty)"/>|<xsl:value-of select="string($temporary)"/>|<xsl:value-of select="number($temporary)"/>|<xsl:value-of select="string($nodes)"/>|<xsl:value-of select="number($nodes)"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><value>12.25</value><n>34</n><n>56</n></doc>".to_vec(),
        )
        .expect("admit variable conversion source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit variable conversion stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable conversions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-variable-conversion", "result", SOURCE))
        .expect("admit variable conversion request");

    let results = execute_transform_set(builder.seal()).expect("execute variable conversions");
    assert_eq!(
        results.by_request["xslt10-variable-conversion"].serialized,
        "7.5|7.5||NaN|12.25|12.25|34|34"
    );
}
