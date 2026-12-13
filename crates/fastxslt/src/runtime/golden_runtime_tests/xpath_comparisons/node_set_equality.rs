use super::{
    Document, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn xslt10_node_set_string_equal_and_not_equal_are_independently_existential() {
    let source = parse_document(
        "memory:node-set-comparison.xml",
        b"<doc><value/><value>x</value></doc>",
        ParseLimits {
            max_events: 16,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:node-set-comparison.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:variable name="values" select="/doc/value"/>
          <xsl:template match="/"><out><xsl:if test="$values = ''">equal|</xsl:if><xsl:if test="$values != ''">not-equal</xsl:if></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 48,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("node-set string comparisons should compile");

    let result = execute_program(
        &program,
        &source,
        "node-set-comparison-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("node-set string comparisons should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "node-set-comparison-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>equal|not-equal</out>");
}

#[test]
fn xslt10_source_node_set_comparisons_are_independently_existential() {
    let source = parse_document(
        "memory:source-node-set-comparison.xml",
        br#"<doc><j l="12" w="33">first</j><j l="17" w="45">second</j><j l="12" w="33">fourth</j></doc>"#,
        ParseLimits {
            max_events: 24,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:source-node-set-comparison.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="doc"><out><xsl:if test="j[@l='12'] = j[@w='33']">if|</xsl:if><xsl:value-of select="j[@l='12'] = j[@w='33']"/>|<xsl:value-of select="j[@l='12'] = j[@w='45']"/>|<xsl:value-of select="j[@l='12'] != j[@l='17']"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 48,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("source node-set comparisons should compile");

    let result = execute_program(
        &program,
        &source,
        "source-node-set-comparison-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("source node-set comparisons should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "source-node-set-comparison-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>if|true|false|true</out>");
}

#[test]
fn xpath10_predicate_compares_relative_child_node_sets_by_string_value() {
    const SOURCE: &str = "urn:fastxslt:xpath10-child-node-set-equality:source";
    const STYLESHEET: &str = "urn:fastxslt:xpath10-child-node-set-equality:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            br"<root><DOCUMENT><TAG1>same</TAG1><TAG2>other</TAG2><TAG2>same</TAG2><TAG3>nested</TAG3><TAG4><TAG5>nested</TAG5></TAG4></DOCUMENT><DOCUMENT><TAG1>left</TAG1><TAG2>right</TAG2><TAG3>x</TAG3><TAG4><TAG5>y</TAG5></TAG4></DOCUMENT></root>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//DOCUMENT[TAG1 = TAG2]">direct</xsl:for-each>|<xsl:for-each select="//DOCUMENT[TAG3 = TAG4/TAG5]">nested</xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile child node-set comparisons");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("child-node-set-equality", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute node-set comparisons");
    assert_eq!(
        results.by_request["child-node-set-equality"].serialized,
        "direct|nested"
    );
}

#[test]
fn xslt10_context_node_set_compares_string_values_with_a_source_variable() {
    const SOURCE: &str = "urn:fastxslt:xslt10-context-variable-node-set:source";
    const LEGACY: &str = "urn:fastxslt:xslt10-context-variable-node-set:legacy";
    const MODERN: &str = "urn:fastxslt:xslt10-context-variable-node-set:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="/"><xsl:call-template name="compare"><xsl:with-param name="Node" select="doc/a"/><xsl:with-param name="Set" select="doc/b"/></xsl:call-template><xsl:call-template name="compare"><xsl:with-param name="Node" select="doc/a"/><xsl:with-param name="Set" select="doc/c"/></xsl:call-template></xsl:template><xsl:template name="compare"><xsl:param name="Node"/><xsl:param name="Set"/><xsl:for-each select="$Set"><xsl:if test=". = $Node"><xsl:value-of select="name()"/>|</xsl:if></xsl:for-each></xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 12_288, 24_576));
    resources
        .admit(
            SOURCE,
            br"<doc><a>same</a><b>same</b><c>different</c></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            LEGACY,
            format!(r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit legacy stylesheet");
    resources
        .admit(
            MODERN,
            format!(r#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit modern stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, LEGACY)
        .expect("compile XSLT 1.0 context/source-node-variable comparison");
    compile_resource(&snapshot, MODERN)
        .expect_err("modern context/source-node-variable comparison remains unsupported");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("context-variable-node-set", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("execute context/source-node-variable comparison");
    assert_eq!(
        results.by_request["context-variable-node-set"].serialized,
        "b|"
    );
}
