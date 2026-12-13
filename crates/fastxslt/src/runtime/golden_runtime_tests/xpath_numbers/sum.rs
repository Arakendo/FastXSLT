use super::{
    Document, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn xslt10_sum_paths_compose_through_template_arguments_and_computed_attributes() {
    let source = parse_document(
        "memory:sum-argument.xml",
        br#"<doc><group rank="2"><a>2</a><a>3</a></group></doc>"#,
        ParseLimits {
            max_events: 20,
            max_depth: 5,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:sum-argument.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:template match="doc"><out><xsl:apply-templates select="group"><xsl:sort select="@rank" data-type="number"/><xsl:with-param name="total" select="sum(group/a)"/></xsl:apply-templates></out></xsl:template>
          <xsl:template match="group"><xsl:param name="total" select="0"/><item rank="{@rank}"><xsl:attribute name="portion"><xsl:value-of select="concat(sum(a),'/', $total)"/></xsl:attribute></item></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 10,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("sum-path arguments and computed attributes should compile");

    let result = execute_program(
        &program,
        &source,
        "sum-argument-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("sum-path arguments and computed attributes should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "sum-argument-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        r#"<out><item rank="2" portion="5/5"></item></out>"#
    );
}

#[test]
fn xslt10_sum_accepts_a_source_node_variable() {
    let source = parse_document(
        "memory:variable-sum.xml",
        br"<doc><n>1</n><n>2</n><n>3</n></doc>",
        ParseLimits {
            max_events: 20,
            max_depth: 5,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:variable-sum.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output omit-xml-declaration="yes"/><xsl:template match="doc"><xsl:variable name="values" select="n"/><out><xsl:value-of select="sum($values)"/></out></xsl:template></xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("variable sum should compile");

    let result = execute_program(
        &program,
        &source,
        "variable-sum-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("variable sum should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "variable-sum-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>6</out>");
}

#[test]
fn xslt10_sum_converts_every_selected_node_and_empty_to_zero() {
    const SOURCE: &str = "urn:fastxslt:xslt10-sum-path:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-sum-path:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="doc"><xsl:value-of select="sum(n)"/>|<xsl:value-of select="sum(n/@value)"/>|<xsl:value-of select="sum(missing)"/>|<xsl:value-of select="sum(bad)"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><n value='1.25'>2.5</n><n value='2.75'>3.5</n><bad>not-a-number</bad></doc>"
                .to_vec(),
        )
        .expect("admit sum source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit sum stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile sum paths");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-sum-path", "result", SOURCE))
        .expect("admit sum request");

    let results = execute_transform_set(builder.seal()).expect("execute sum paths");
    assert_eq!(
        results.by_request["xslt10-sum-path"].serialized,
        "6|4|0|NaN"
    );
}
