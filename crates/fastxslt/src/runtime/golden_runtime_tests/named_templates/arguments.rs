use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_template_argument_for_each_builds_one_temporary_text_value() {
    const SOURCE: &str = "urn:fastxslt:argument-for-each:source";
    const STYLESHEET: &str = "urn:fastxslt:argument-for-each:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:call-template name="emit"><xsl:with-param name="joined"><xsl:for-each select="doc/a"><xsl:value-of select="."/></xsl:for-each></xsl:with-param></xsl:call-template></xsl:template><xsl:template name="emit"><xsl:param name="joined"/><out><xsl:value-of select="$joined"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><a>one</a><a>two</a></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("argument-for-each", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["argument-for-each"].serialized,
        "<out>onetwo</out>"
    );
}

#[test]
fn xslt10_template_argument_constructs_a_mixed_temporary_tree() {
    const SOURCE: &str = "urn:fastxslt:argument-tree:source";
    const STYLESHEET: &str = "urn:fastxslt:argument-tree:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:call-template name="emit"><xsl:with-param name="tree">Please <b>BOLD THIS</b> now.</xsl:with-param></xsl:call-template></out></xsl:template><xsl:template name="emit"><xsl:param name="tree"/><xsl:copy-of select="$tree"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("argument-tree", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["argument-tree"].serialized,
        "<out>Please <b>BOLD THIS</b> now.</out>"
    );
}

#[test]
fn xslt10_template_argument_materializes_a_nested_template_call() {
    const SOURCE: &str = "urn:fastxslt:argument-nested-call:source";
    const STYLESHEET: &str = "urn:fastxslt:argument-nested-call:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:template match="/"><out><xsl:call-template name="outer"><xsl:with-param name="tree"><xsl:call-template name="inner"><xsl:with-param name="text" select="'ok'"/></xsl:call-template></xsl:with-param></xsl:call-template></out></xsl:template>
      <xsl:template name="inner"><xsl:param name="text"/><child><xsl:value-of select="$text"/></child></xsl:template>
      <xsl:template name="outer"><xsl:param name="tree"/><xsl:copy-of select="$tree"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit nested-call argument source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit nested-call argument stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile nested template-call argument constructor");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("nested-call", "result", SOURCE))
        .expect("admit nested-call argument request");

    let results = execute_transform_set(builder.seal()).expect("execute nested-call argument");
    assert_eq!(
        results.by_request["nested-call"].serialized,
        "<out><child>ok</child></out>"
    );
}

#[test]
fn xslt10_template_arguments_reuse_variable_numeric_arithmetic() {
    const SOURCE: &str = "urn:fastxslt:argument-variable-arithmetic:source";
    const STYLESHEET: &str = "urn:fastxslt:argument-variable-arithmetic:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:template match="/"><xsl:variable name="one" select="1"/><xsl:call-template name="emit"><xsl:with-param name="value" select="$one + 1"/></xsl:call-template></xsl:template>
      <xsl:template name="emit"><xsl:param name="value" select="0"/><out><xsl:value-of select="$value"/></out></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit argument-arithmetic source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit argument-arithmetic stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile argument variable arithmetic");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("argument-arithmetic", "result", SOURCE))
        .expect("admit argument-arithmetic request");
    let results =
        execute_transform_set(builder.seal()).expect("execute argument variable arithmetic");
    assert_eq!(
        results.by_request["argument-arithmetic"].serialized,
        "<out>2</out>"
    );
}

#[test]
fn xslt10_template_arguments_reuse_context_lexical_name() {
    const SOURCE: &str = "urn:fastxslt:argument-context-name:source";
    const STYLESHEET: &str = "urn:fastxslt:argument-context-name:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example">
      <xsl:output method="text"/>
      <xsl:template match="/"><xsl:apply-templates select="p:doc"/></xsl:template>
      <xsl:template match="p:doc"><xsl:call-template name="emit"><xsl:with-param name="value" select="name(.)"/></xsl:call-template></xsl:template>
      <xsl:template name="emit"><xsl:param name="value"/><xsl:value-of select="$value"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br#"<p:doc xmlns:p="urn:example"/>"#.to_vec())
        .expect("admit argument-context-name source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit argument-context-name stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile context-name argument");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("argument-context-name", "result", SOURCE))
        .expect("admit argument-context-name request");
    let results = execute_transform_set(builder.seal()).expect("execute context-name argument");
    assert_eq!(
        results.by_request["argument-context-name"].serialized,
        "p:doc"
    );
}

#[test]
fn xslt10_template_argument_composes_concat_with_variable_string_conversion() {
    const SOURCE: &str = "urn:fastxslt:concat-argument-string:source";
    const STYLESHEET: &str = "urn:fastxslt:concat-argument-string:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br"<doc><value>first</value><value>second</value></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:variable name="values" select="doc/value"/><xsl:call-template name="emit"><xsl:with-param name="value" select="concat('value=', string($values))"/></xsl:call-template></xsl:template><xsl:template name="emit"><xsl:param name="value" select="'bad'"/><xsl:value-of select="$value"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile concat template argument");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("concat-argument-string", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute concat argument");
    assert_eq!(
        results.by_request["concat-argument-string"].serialized,
        "value=first"
    );
}

#[test]
fn modern_named_template_arguments_share_numeric_string_and_context_primitives() {
    const SOURCE: &str = "urn:fastxslt:modern-recursion-primitives:source";
    const STYLESHEET: &str = "urn:fastxslt:modern-recursion-primitives:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc>abc</doc>".to_vec())
        .expect("admit modern recursion source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:call-template name="reverse"><xsl:with-param name="index" select="3"/></xsl:call-template><xsl:apply-templates select="doc"/></xsl:template><xsl:template name="reverse"><xsl:param name="index"/><xsl:if test="$index != 0"><xsl:call-template name="reverse"><xsl:with-param name="index" select="$index - 1"/></xsl:call-template><xsl:value-of select="concat($index, '|')"/></xsl:if></xsl:template><xsl:template match="doc"><xsl:call-template name="emit"><xsl:with-param name="value" select="string-length(.)"/></xsl:call-template></xsl:template><xsl:template name="emit"><xsl:param name="value"/><xsl:value-of select="$value"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit modern recursion stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile modern named-template argument primitives");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("modern-recursion", "result", SOURCE))
        .expect("admit modern recursion request");

    let results = execute_transform_set(builder.seal())
        .expect("execute modern named-template argument primitives");
    assert_eq!(results.by_request["modern-recursion"].serialized, "1|2|3|3");
}

#[test]
fn xslt10_recursive_template_counts_content_built_parameter_strings() {
    const SOURCE: &str = "urn:fastxslt:recursive-string-parameter:source";
    const STYLESHEET: &str = "urn:fastxslt:recursive-string-parameter:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit recursive-string source");
    resources
        .admit(
            STYLESHEET,
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="max" select="3"/><xsl:template match="/"><out><xsl:call-template name="loop"><xsl:with-param name="value" select="'😀'"/></xsl:call-template></out></xsl:template><xsl:template name="loop"><xsl:param name="value" select="''"/><xsl:value-of select="string-length($value)"/><xsl:text>:</xsl:text><xsl:value-of select="$value"/><xsl:text>|</xsl:text><xsl:if test="string-length($value) &lt; $max"><xsl:call-template name="loop"><xsl:with-param name="value"><xsl:value-of select="concat($value,'é')"/></xsl:with-param></xsl:call-template></xsl:if></xsl:template></xsl:stylesheet>"#.as_bytes().to_vec(),
        )
        .expect("admit recursive-string stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile recursive content-built parameter stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("recursive-string", "result", SOURCE))
        .expect("admit recursive-string request");

    let results = execute_transform_set(builder.seal())
        .expect("execute recursive content-built parameter stylesheet");
    assert_eq!(
        results.by_request["recursive-string"].serialized,
        "<out>1:😀|2:😀é|3:😀éé|</out>"
    );
}

#[test]
fn xslt10_content_built_numeric_parameters_reuse_typed_value_evaluation() {
    const SOURCE: &str = "urn:fastxslt:recursive-numeric-parameter:source";
    const STYLESHEET: &str = "urn:fastxslt:recursive-numeric-parameter:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><item repeat=\"3\">A</item></doc>".to_vec())
        .expect("admit recursive-numeric source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/item"/></out></xsl:template><xsl:template match="item"><xsl:call-template name="loop"><xsl:with-param name="stop"><xsl:value-of select="@repeat"/></xsl:with-param></xsl:call-template></xsl:template><xsl:template name="loop"><xsl:param name="start">1</xsl:param><xsl:param name="stop">1</xsl:param><xsl:param name="step">1</xsl:param><xsl:value-of select="."/><xsl:if test="$start = 2"><xsl:text>B</xsl:text></xsl:if><xsl:if test="$start &lt; $stop"><xsl:call-template name="loop"><xsl:with-param name="stop"><xsl:value-of select="$stop"/></xsl:with-param><xsl:with-param name="start"><xsl:value-of select="$start + $step"/></xsl:with-param></xsl:call-template></xsl:if></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit recursive-numeric stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile recursive numeric parameter stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("recursive-numeric", "result", SOURCE))
        .expect("admit recursive-numeric request");

    let results = execute_transform_set(builder.seal())
        .expect("execute recursive numeric parameter stylesheet");
    assert_eq!(
        results.by_request["recursive-numeric"].serialized,
        "<out>AABA</out>"
    );
}

#[test]
fn xslt10_recursive_numeric_parameters_compare_against_literal_bounds() {
    const SOURCE: &str = "urn:fastxslt:recursive-literal-bound:source";
    const STYLESHEET: &str = "urn:fastxslt:recursive-literal-bound:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit recursive-literal-bound source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:call-template name="loop"/></xsl:template><xsl:template name="loop"><xsl:param name="value" select="1"/><xsl:if test="4 &gt; $value"><xsl:value-of select="$value"/></xsl:if><xsl:if test="$value &lt; 3"><xsl:call-template name="loop"><xsl:with-param name="value" select="$value + 1"/></xsl:call-template></xsl:if></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit recursive-literal-bound stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile recursive variable-to-literal comparison");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("recursive-literal-bound", "result", SOURCE))
        .expect("admit recursive-literal-bound request");

    let results = execute_transform_set(builder.seal())
        .expect("execute recursive variable-to-literal comparison");
    assert_eq!(
        results.by_request["recursive-literal-bound"].serialized,
        "123"
    );
}

#[test]
fn xslt10_template_argument_converts_a_temporary_tree_variable_to_string() {
    const SOURCE: &str = "urn:fastxslt:template-argument-variable-string:source";
    const STYLESHEET: &str = "urn:fastxslt:template-argument-variable-string:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="value"><xsl:value-of select="//Test/@a"/>x</xsl:variable><xsl:template match="/"><xsl:call-template name="emit"><xsl:with-param name="argument" select="string($value)"/></xsl:call-template></xsl:template><xsl:template name="emit"><xsl:param name="argument"/><out><xsl:value-of select="$argument"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, br#"<doc><Test a="A"/></doc>"#.to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile variable string template argument");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "template-argument-variable-string",
            "result",
            SOURCE,
        ))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute variable string template argument");

    assert_eq!(
        results.by_request["template-argument-variable-string"].serialized,
        "<out>Ax</out>"
    );
}
