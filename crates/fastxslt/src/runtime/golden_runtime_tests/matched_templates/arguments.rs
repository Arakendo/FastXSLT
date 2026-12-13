use super::{
    Document, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn template_arguments_preserve_existential_source_path_equality() {
    let source = parse_document(
        "memory:path-equality-argument.xml",
        b"<doc><a>x</a><b>x</b><b>y</b></doc>",
        ParseLimits {
            max_events: 20,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:path-equality-argument.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="doc"><out><xsl:apply-templates select="a"><xsl:with-param name="eq" select="a=b"/><xsl:with-param name="ne" select="a!=b"/></xsl:apply-templates></out></xsl:template>
          <xsl:template match="a"><xsl:param name="eq" select="0"/><xsl:param name="ne" select="0"/><xsl:if test="$eq">equal|</xsl:if><xsl:if test="$ne">not-equal</xsl:if></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 10,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("source-path equality arguments should compile");

    let result = execute_program(
        &program,
        &source,
        "path-equality-argument-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("source-path equality arguments should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "path-equality-argument-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>equal|not-equal</out>");
}

#[test]
fn current_source_node_arguments_compose_with_computed_attributes() {
    const SOURCE: &str = "urn:fastxslt:current-argument:source";
    const STYLESHEET: &str = "urn:fastxslt:current-argument:stylesheet";
    let stylesheet =
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="xml" omit-xml-declaration="yes"/>
      <xsl:template match="doc"><out><xsl:apply-templates select="foo"><xsl:with-param name="node" select="current()"/></xsl:apply-templates></out></xsl:template>
      <xsl:template match="foo"><xsl:param name="node"/><content><xsl:attribute name="from"><xsl:value-of select="@name"/></xsl:attribute><xsl:attribute name="size"><xsl:value-of select="count($node)"/></xsl:attribute><xsl:value-of select="normalize-space($node)"/></content></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc>alpha <foo name=\"x\"/> omega</doc>".to_vec())
        .expect("admit current-node argument source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit current-node argument stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile current-node argument");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("current-node-argument", "result", SOURCE))
        .expect("admit current-node argument request");

    let results = execute_transform_set(builder.seal()).expect("execute current-node argument");
    assert_eq!(
        results.by_request["current-node-argument"].serialized,
        r#"<out><content from="x" size="1">alpha omega</content></out>"#
    );
}

#[test]
fn xslt10_apply_templates_accepts_content_and_qname_arguments() {
    const SOURCE: &str = "urn:fastxslt:xslt10-apply-argument-qname:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-apply-argument-qname:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
        xmlns:decl="urn:fastxslt:arguments"
        xmlns:use="urn:fastxslt:arguments"
        exclude-result-prefixes="decl use">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:call-template name="emit"><xsl:with-param name="decl:called">Call</xsl:with-param></xsl:call-template><xsl:text>|</xsl:text><xsl:apply-templates select="doc/item"><xsl:with-param name="decl:value">Book</xsl:with-param></xsl:apply-templates></out></xsl:template>
        <xsl:template name="emit"><xsl:param name="use:called">missing</xsl:param><xsl:value-of select="$decl:called"/></xsl:template>
        <xsl:template match="item"><xsl:param name="use:value">Magazine</xsl:param><xsl:value-of select="$decl:value"/><xsl:text>:</xsl:text><xsl:apply-templates select="title"><xsl:with-param name="plain" select="title/text()"/></xsl:apply-templates><xsl:text>|</xsl:text></xsl:template>
        <xsl:template match="title"><xsl:param name="plain">missing</xsl:param><xsl:value-of select="$plain"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br"<doc><item><title>One</title></item><item><title>Two</title></item></doc>".to_vec(),
        )
        .expect("admit apply-argument source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit apply-argument stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile content and QName apply-template arguments");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("apply-argument", "result", SOURCE))
        .expect("admit apply-argument request");

    let results = execute_transform_set(builder.seal()).expect("execute apply-template arguments");
    assert_eq!(
        results.by_request["apply-argument"].serialized,
        "<out>Call|Book:One|Book:Two|</out>"
    );
}
