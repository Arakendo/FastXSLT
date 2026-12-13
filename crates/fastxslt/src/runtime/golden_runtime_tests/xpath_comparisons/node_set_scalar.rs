use super::{
    Document, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder, ResultNode,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request,
};

#[test]
fn xslt10_variable_pair_comparison_supports_mixed_node_set_scalar_pairs() {
    let source = parse_document(
        "memory:node-set-pair.xml",
        b"<doc><left>x</left><right>x</right></doc>",
        ParseLimits {
            max_events: 16,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:node-set-pair.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:variable name="left" select="/doc/left"/>
          <xsl:variable name="right" select="'scalar'"/>
          <xsl:template match="/"><xsl:value-of select="$left=$right"/></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("variable pair comparison should compile to an explicit runtime boundary");

    let result = execute_program(
        &program,
        &source,
        "node-set-pair-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("mixed node-set/scalar comparison should execute");

    assert!(matches!(result.children.as_slice(), [ResultNode::Text(text)] if text == "false"));
}

#[test]
fn xslt10_node_set_boolean_comparisons_use_effective_boolean_value() {
    const SOURCE: &str = "urn:fastxslt:xslt10-node-set-boolean:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-node-set-boolean:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="doc">
            <xsl:variable name="nodes" select="items/item"/>
            <xsl:variable name="words" select="words/word"/>
            <xsl:variable name="numbers" select="numbers/number"/>
            <xsl:variable name="missing" select="missing/item"/>
            <out>
                <e><xsl:value-of select="$nodes=true()"/></e>
                <ne><xsl:value-of select="not($nodes=true())"/></ne>
                <n><xsl:value-of select="true()!=$nodes"/></n>
                <nn><xsl:value-of select="not(true()!=$nodes)"/></nn>
                <se><xsl:value-of select="$words='foo'"/></se>
                <sn><xsl:value-of select="not($words!='foo')"/></sn>
                <ne><xsl:value-of select="$numbers=34"/></ne>
                <nn2><xsl:value-of select="$numbers!=34"/></nn2>
                <empty><xsl:value-of select="not($missing!='foo')"/></empty>
            </out>
        </xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><items><item/></items><words><word>foo</word><word>bar</word></words><numbers><number>10</number><number>34</number></numbers></doc>".to_vec(),
        )
        .expect("admit node-set boolean source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit node-set boolean stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile node-set boolean");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-node-set-boolean", "result", SOURCE))
        .expect("admit node-set boolean request");

    let results = execute_transform_set(builder.seal()).expect("execute node-set boolean");
    assert_eq!(
        results.by_request["xslt10-node-set-boolean"].serialized,
        "<out><e>true</e><ne>false</ne><n>false</n><nn>true</nn><se>true</se><sn>false</sn><ne>true</ne><nn2>true</nn2><empty>true</empty></out>"
    );
}

#[test]
fn xslt10_path_numeric_comparison_accepts_decimal_node_values() {
    const SOURCE: &str = "urn:fastxslt:path-decimal-comparison:source";
    const STYLESHEET: &str = "urn:fastxslt:path-decimal-comparison:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br"<doc><item><growth>-1.5</growth></item><item><growth>0</growth></item><item><growth>0.5</growth></item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/item"><value><xsl:if test="growth &lt; 0"><xsl:attribute name="negative">yes</xsl:attribute></xsl:if><xsl:value-of select="growth"/></value></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile XPath 1.0 decimal node comparison");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("path-decimal-comparison", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute XPath 1.0 decimal node comparison");
    assert_eq!(
        results.by_request["path-decimal-comparison"].serialized,
        r#"<out><value negative="yes">-1.5</value><value>0</value><value>0.5</value></out>"#
    );
}
