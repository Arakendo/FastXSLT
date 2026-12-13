use super::{
    Document, FailureCategory, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn source_variable_paths_apply_predicate_focus_per_root() {
    const SOURCE: &str = "urn:fastxslt:source-variable-predicate:source";
    const STYLESHEET: &str = "urn:fastxslt:source-variable-predicate:stylesheet";
    let stylesheet =
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="xml" omit-xml-declaration="yes"/>
      <xsl:variable name="all" select="//OL[@real='yes']"/>
      <xsl:template match="/"><out><xsl:apply-templates select="$all/LI[@flag][last()]"/></out></xsl:template>
      <xsl:template match="LI[@flag]"><xsl:value-of select="."/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><OL real=\"yes\"><LI flag=\"yes\">A</LI><LI flag=\"yes\">B</LI></OL><OL real=\"yes\"><LI flag=\"yes\">C</LI><LI>D</LI></OL></doc>".to_vec(),
        )
        .expect("admit source-variable predicate source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit source-variable predicate stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile source-variable predicate path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("source-variable-predicate", "result", SOURCE))
        .expect("admit source-variable predicate request");

    let results =
        execute_transform_set(builder.seal()).expect("execute source-variable predicate path");
    assert_eq!(
        results.by_request["source-variable-predicate"].serialized,
        "<out>BC</out>"
    );
}

#[test]
fn xslt10_source_variable_descendant_text_path_uses_each_bound_root() {
    const SOURCE: &str = "urn:fastxslt:source-variable-descendant-text:source";
    const STYLESHEET: &str = "urn:fastxslt:source-variable-descendant-text:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><p>a<b>b</b>c</p><p>d</p></doc>".to_vec())
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:variable name="nodes" select="*/p"/><xsl:for-each select="$nodes//text()"><v><xsl:value-of select="."/></v></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("source-variable-descendant-text", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("execute source-variable descendant text path");

    assert_eq!(
        results.by_request["source-variable-descendant-text"].serialized,
        "<out><v>a</v><v>b</v><v>c</v><v>d</v></out>"
    );
}

#[test]
fn xslt10_result_tree_fragment_cannot_use_descendant_path_navigation() {
    const SOURCE: &str = "urn:fastxslt:result-tree-fragment-path:source";
    const STYLESHEET: &str = "urn:fastxslt:result-tree-fragment-path:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:variable name="tree"><a>text</a></xsl:variable><xsl:for-each select="$tree//text()"><xsl:value-of select="."/></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("result-tree-fragment-path", "result", SOURCE))
        .expect("admit request");

    let failure = execute_transform_set(builder.seal())
        .expect_err("XSLT 1.0 result-tree fragments are not node sets");

    assert_eq!(failure.code, "XPTY0004");
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn source_node_global_paths_execute_in_for_each_without_temporary_tree_dispatch() {
    let source = parse_document(
        "memory:source-node-global.xml",
        b"<root><group><item>A</item><item>B</item></group></root>",
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:source-node-global.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:param name="all" select="//group"/>
          <xsl:template match="/">
            <out><xsl:for-each select="$all/item"><xsl:value-of select="."/></xsl:for-each></out>
          </xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("source-node global path should compile");

    let result = execute_program(
        &program,
        &source,
        "source-node-global-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("source-node global path should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "source-node-global-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(
        serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><out>AB</out>"
    );
}

#[test]
fn source_node_local_variables_execute_directly_in_for_each() {
    const SOURCE: &str = "urn:fastxslt:local-node-variable:source";
    const STYLESHEET: &str = "urn:fastxslt:local-node-variable:stylesheet";
    let stylesheet =
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="xml" omit-xml-declaration="yes"/>
      <xsl:template match="/">
        <xsl:variable name="which" select="root/group/item"/>
        <out><first><xsl:value-of select="$which"/></first><all><xsl:for-each select="$which"><xsl:value-of select="."/></xsl:for-each></all><applied><xsl:apply-templates select="$which" mode="local"/></applied></out>
      </xsl:template>
      <xsl:template match="item" mode="local"><xsl:value-of select="."/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<root><group><item>A</item><item>B</item></group></root>".to_vec(),
        )
        .expect("admit local node-variable source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit local node-variable stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile local node variable");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("local-node-variable", "result", SOURCE))
        .expect("admit local node-variable request");

    let results = execute_transform_set(builder.seal()).expect("execute local node variable");
    assert_eq!(
        results.by_request["local-node-variable"].serialized,
        "<out><first>A</first><all>AB</all><applied>AB</applied></out>"
    );
}
