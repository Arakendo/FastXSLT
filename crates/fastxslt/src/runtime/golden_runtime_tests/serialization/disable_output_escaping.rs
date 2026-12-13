use super::{
    Document, InvocationControl, ParseLimits, execute_program, parse_document, serialize_xml,
};

#[test]
fn xslt10_disable_output_escaping_is_a_private_serialization_marker() {
    let source = parse_document(
        "memory:doe-source.xml",
        b"<doc><value>&lt;from-value/&gt;</value></doc>",
        ParseLimits {
            max_events: 16,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:doe-stylesheet.xsl",
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:text>&lt;escaped/&gt;</xsl:text><xsl:text disable-output-escaping="yes">&lt;literal/&gt;</xsl:text><xsl:value-of select="doc/value" disable-output-escaping="yes"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("marked XSLT 1.0 text should compile");

    let result = execute_program(
        &program,
        &source,
        "doe-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("marked text should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "doe-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("marked text should serialize");

    assert_eq!(
        serialized,
        "<out>&lt;escaped/&gt;<literal/><from-value/></out>"
    );
}

#[test]
fn xslt10_disable_output_escaping_survives_temporary_copy_but_not_string_constructors() {
    let source = parse_document(
        "memory:doe-context-source.xml",
        b"<doc><value>&lt;raw/&gt;</value></doc>",
        ParseLimits {
            max_events: 16,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:doe-context-stylesheet.xsl",
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:variable name="marked"><xsl:text disable-output-escaping="yes">&lt;b&gt;bold&lt;/b&gt;</xsl:text></xsl:variable><out><xsl:attribute name="a"><xsl:text disable-output-escaping="yes">&lt;attr&gt;</xsl:text></xsl:attribute><xsl:comment><xsl:value-of select="doc/value" disable-output-escaping="yes"/></xsl:comment><xsl:processing-instruction name="p"><xsl:value-of select="doc/value" disable-output-escaping="yes"/></xsl:processing-instruction><xsl:copy-of select="$marked"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("marked XSLT 1.0 contexts should compile");

    let result = execute_program(
        &program,
        &source,
        "doe-context-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("marked contexts should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "doe-context-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("marked contexts should serialize");

    assert_eq!(
        serialized,
        "<out a=\"&lt;attr&gt;\"><!--<raw/>--><?p <raw/>?><b>bold</b></out>"
    );
}
