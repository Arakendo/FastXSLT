use super::{
    Document, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn forward_global_alias_executes_after_its_dependency() {
    let source = parse_document(
        "memory:forward-global-alias.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:forward-global-alias.xsl",
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="first" select="$later"/><xsl:variable name="later" select="'resolved'"/><xsl:template match="/"><out><xsl:value-of select="$first"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("forward global alias should compile");

    let result = execute_program(
        &program,
        &source,
        "forward-global-alias-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("forward global alias should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "forward-global-alias-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>resolved</out>");
}

#[test]
fn xslt10_global_concat_executes_after_forward_dependencies() {
    let source = parse_document(
        "memory:xslt10-global-concat.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:xslt10-global-concat.xsl",
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="first" select="concat('first:', $later, ':', $middle)"/><xsl:variable name="middle" select="concat('middle:', $later)"/><xsl:variable name="later" select="'value'"/><xsl:template match="/"><out><xsl:value-of select="$first"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("global concat should compile");

    let result = execute_program(
        &program,
        &source,
        "xslt10-global-concat-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("global concat should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "xslt10-global-concat-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>first:value:middle:value</out>");
}

#[test]
fn xslt10_global_text_parts_resolve_forward_dependencies_before_materialization() {
    const SOURCE: &str = "urn:fastxslt:global-text-parts:source";
    const STYLESHEET: &str = "urn:fastxslt:global-text-parts:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="first">before:<xsl:value-of select="$later"/>:<xsl:value-of select="$middle"/></xsl:variable><xsl:variable name="middle"><xsl:value-of select="$later"/></xsl:variable><xsl:variable name="later"><xsl:value-of select="'value'"/></xsl:variable><xsl:template match="/"><out><xsl:copy-of select="$first"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<unused/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile global text parts");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-text-parts", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute global text parts");

    assert_eq!(
        results.by_request["global-text-parts"].serialized,
        "<out>before:value:value</out>"
    );
}

#[test]
fn xslt10_global_conditional_text_uses_an_ordered_global_dependency() {
    const SOURCE: &str = "urn:fastxslt:global-conditional-text:source";
    const STYLESHEET: &str = "urn:fastxslt:global-conditional-text:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="result"><xsl:choose><xsl:when test="$input='bar'"><xsl:text>matched</xsl:text></xsl:when><xsl:otherwise><xsl:text>not matched</xsl:text></xsl:otherwise></xsl:choose></xsl:variable><xsl:variable name="input"><xsl:value-of select="/doc/value"/></xsl:variable><xsl:template match="/"><out><xsl:value-of select="$result"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<doc><value>bar</value></doc>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile conditional global");
    assert_eq!(program.global_bindings[0].name, "input");
    assert_eq!(program.global_bindings[1].name, "result");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-conditional-text", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute conditional global");

    assert_eq!(
        results.by_request["global-conditional-text"].serialized,
        "<out>matched</out>"
    );
}
