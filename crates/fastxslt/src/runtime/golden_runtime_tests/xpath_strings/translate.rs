use super::{
    Document, FailureCategory, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn xslt10_translate_composes_with_normalized_source_node_variable() {
    let source = parse_document(
        "memory:normalized-variable-translate.xml",
        br"<doc><value>  first&#x9; second  </value></doc>",
        ParseLimits {
            max_events: 16,
            max_depth: 5,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:normalized-variable-translate.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output omit-xml-declaration="yes"/><xsl:template match="doc"><xsl:variable name="value" select="value"/><out><xsl:value-of select="translate(normalize-space($value), ' ', '_')"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("normalized variable translation should compile");

    let result = execute_program(
        &program,
        &source,
        "normalized-variable-translate-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("normalized variable translation should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "normalized-variable-translate-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>first_second</out>");
}

#[test]
fn xslt10_translate_accepts_concatenated_variable_maps() {
    let source = parse_document(
        "memory:concat-map-translate.xml",
        br"<doc><letters>abc</letters><mapped>XYZ</mapped></doc>",
        ParseLimits {
            max_events: 20,
            max_depth: 5,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:concat-map-translate.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output omit-xml-declaration="yes"/><xsl:template match="doc"><xsl:variable name="first" select="'ab'"/><xsl:variable name="last" select="'c'"/><out><xsl:value-of select="translate(letters, concat($first,$last), 'XYZ')"/>|<xsl:value-of select="translate(mapped, 'XYZ', concat($first,$last))"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 48,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("concatenated translation maps should compile");

    let result = execute_program(
        &program,
        &source,
        "concat-map-translate-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("concatenated translation maps should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "concat-map-translate-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>XYZ|abc</out>");
}

#[test]
fn xslt10_context_translate_composes_with_starts_with_boolean() {
    const SOURCE: &str = "urn:fastxslt:xslt10-context-translate-boolean:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-context-translate-boolean:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            "<doc><value>42😀</value><value>alpha</value></doc>"
                .as_bytes()
                .to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc/value"><xsl:if test="starts-with(translate(., '0123456789😀', '9999999999Z'), '9')"><xsl:value-of select="."/>|</xsl:if></xsl:for-each></xsl:template></xsl:stylesheet>"#.as_bytes().to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 context translate predicate");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("context-translate", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute context predicate");
    assert_eq!(results.by_request["context-translate"].serialized, "42😀|");
}

#[test]
fn modern_context_translate_boolean_composition_remains_unsupported() {
    const STYLESHEET: &str = "urn:fastxslt:modern-context-translate-boolean:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 4_096, 8_192));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:if test="starts-with(translate(., 'a', 'A'), 'A')"><out/></xsl:if></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();

    let failure = compile_resource(&snapshot, STYLESHEET)
        .expect_err("modern nested string composition remains unsupported");

    assert_eq!(failure.code, "FXXP1002");
    assert_eq!(failure.category, FailureCategory::Unsupported);
}
