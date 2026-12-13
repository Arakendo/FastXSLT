use super::{
    Document, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn static_contains_local_variable_reuses_atomic_boolean_execution() {
    let source = parse_document(
        "memory:static-contains.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:static-contains.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="/"><xsl:variable name="found" select="contains('foo','o')"/><out><xsl:if test="$found">yes</xsl:if></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("static contains variable should compile");

    let result = execute_program(
        &program,
        &source,
        "static-contains-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("static contains variable should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "static-contains-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>yes</out>");
}

#[test]
fn static_integral_arithmetic_local_variable_copies_as_an_atomic_value() {
    let source = parse_document(
        "memory:static-arithmetic.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:static-arithmetic.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="/"><xsl:variable name="value" select="10+7"/><out><xsl:copy-of select="$value"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("static arithmetic variable should compile");

    let result = execute_program(
        &program,
        &source,
        "static-arithmetic-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("static arithmetic variable should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "static-arithmetic-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>17</out>");
}

#[test]
fn local_atomic_variable_alias_preserves_the_bound_type_and_value() {
    let source = parse_document(
        "memory:atomic-alias.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:atomic-alias.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="doc"><xsl:variable name="first" select="'value'"/><xsl:variable name="second" select="$first"/><out><xsl:value-of select="$second"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("local atomic aliases should compile");

    let result = execute_program(
        &program,
        &source,
        "atomic-alias-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("local atomic aliases should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "atomic-alias-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>value</out>");
}

#[test]
fn local_integer_literal_variables_reuse_typed_atomic_bindings() {
    const SOURCE: &str = "urn:fastxslt:local-integer-literal:source";
    const STYLESHEET: &str = "urn:fastxslt:local-integer-literal:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:template match="/"><xsl:variable name="one" select="1"/><xsl:variable name="two" select="2"/><out><xsl:value-of select="$one"/><xsl:text>|</xsl:text><xsl:if test="$two = 2">typed</xsl:if></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit local-integer source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit local-integer stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile local integer literal variables");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("local-integer", "result", SOURCE))
        .expect("admit local-integer request");
    let results =
        execute_transform_set(builder.seal()).expect("execute local integer literal variables");
    assert_eq!(
        results.by_request["local-integer"].serialized,
        "<out>1|typed</out>"
    );
}
