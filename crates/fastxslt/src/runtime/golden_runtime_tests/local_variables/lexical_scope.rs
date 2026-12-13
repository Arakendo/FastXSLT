use super::{
    Document, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn static_string_local_variable_shadows_an_outer_binding_lexically() {
    let source = parse_document(
        "memory:static-string-local.xml",
        b"<doc><child/></doc>",
        ParseLimits {
            max_events: 12,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:static-string-local.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="/"><xsl:variable name="value" select="'outer'"/><out><xsl:value-of select="$value"/><xsl:apply-templates/></out></xsl:template>
          <xsl:template match="doc"><xsl:variable name="value" select="'inner'"/><xsl:value-of select="$value"/></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 48,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("static string locals should compile");

    let result = execute_program(
        &program,
        &source,
        "static-string-local-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("static string locals should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "static-string-local-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>outerinner</out>");
}

#[test]
fn xslt10_text_tree_variable_avts_shadow_across_nested_scope() {
    const SOURCE: &str = "urn:fastxslt:text-tree-variable-shadow:source";
    const STYLESHEET: &str = "urn:fastxslt:text-tree-variable-shadow:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><xsl:variable name="bar">outer</xsl:variable><outer bar="{$bar}"><xsl:for-each select="./*"><xsl:variable name="bar">inner</xsl:variable><inner bar="{$bar}"/></xsl:for-each></outer></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile text-tree shadowing");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("text-tree-variable-shadow", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute text-tree shadowing");
    assert_eq!(
        results.by_request["text-tree-variable-shadow"].serialized,
        "<outer bar=\"outer\"><inner bar=\"inner\"></inner></outer>"
    );
}

#[test]
fn local_variable_initializer_can_reference_a_same_named_global() {
    let source = parse_document(
        "memory:local-global-shadow.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:local-global-shadow.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:variable name="suffix" select="'tree'"/>
          <xsl:variable name="value">global <xsl:value-of select="$suffix"/></xsl:variable>
          <xsl:template match="doc"><xsl:variable name="value" select="$value"/><out><xsl:value-of select="$value"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("same-named global fallback should compile");

    let result = execute_program(
        &program,
        &source,
        "local-global-shadow-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("local initializer should see the same-named global binding");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "local-global-shadow-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>global tree</out>");
}
