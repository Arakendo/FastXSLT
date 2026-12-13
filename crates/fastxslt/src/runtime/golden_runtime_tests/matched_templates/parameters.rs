use super::{
    Document, FailureCategory, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request, serialize_xml,
};

#[test]
fn static_string_function_can_supply_a_template_parameter_default() {
    let source = parse_document(
        "memory:static-template-parameter.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:static-template-parameter.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:variable name="implicit-empty"/>
          <xsl:template match="doc"><xsl:param name="explicit-empty" select="substring-before('a','z')"/><out><xsl:value-of select="$explicit-empty=$implicit-empty"/></out></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("static template parameter default should compile");

    let result = execute_program(
        &program,
        &source,
        "static-template-parameter-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("static template parameter default should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "static-template-parameter-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>true</out>");
}

#[test]
fn xslt10_template_parameter_default_can_navigate_an_earlier_source_node_parameter() {
    const SOURCE: &str = "urn:fastxslt:variable-rooted-parameter-default:source";
    const STYLESHEET: &str = "urn:fastxslt:variable-rooted-parameter-default:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item id=\"first\"/><item id=\"second\"/></doc>".to_vec(),
        )
        .expect("admit variable-rooted-default source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:param name="root" select="/"/><xsl:param name="first" select="$root//item[1]"/><out><xsl:for-each select="$first"><xsl:value-of select="@id"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit variable-rooted-default stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile variable-rooted template parameter default");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("variable-rooted-default", "result", SOURCE))
        .expect("admit variable-rooted-default request");

    let results = execute_transform_set(builder.seal())
        .expect("execute variable-rooted template parameter default");
    assert_eq!(
        results.by_request["variable-rooted-default"].serialized,
        "<out>first</out>"
    );
}

#[test]
fn xslt10_template_parameter_content_builds_an_invocation_owned_temporary_tree() {
    const SOURCE: &str = "urn:fastxslt:constructed-parameter-default:source";
    const STYLESHEET: &str = "urn:fastxslt:constructed-parameter-default:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:apply-templates select="doc"/></xsl:template><xsl:template match="doc"><xsl:param name="value"><author><xsl:value-of select="name"/></author></xsl:param><out><xsl:copy-of select="$value"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><name>Andy</name></doc>".to_vec())
        .expect("admit constructed-default source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit constructed-default stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 constructed parameter default");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("constructed-parameter-default", "result", SOURCE))
        .expect("admit constructed-default request");

    let results = execute_transform_set(builder.seal())
        .expect("execute XSLT 1.0 constructed parameter default");
    assert_eq!(
        results.by_request["constructed-parameter-default"].serialized,
        "<out><author>Andy</author></out>"
    );

    let modern = stylesheet
        .windows(b"version=\"1.0\"".len())
        .position(|window| window == b"version=\"1.0\"")
        .expect("stylesheet carries an XSLT 1.0 version");
    let mut modern_stylesheet = stylesheet.to_vec();
    modern_stylesheet[modern + b"version=\"".len()] = b'3';
    let mut modern_resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    modern_resources
        .admit(SOURCE, b"<doc><name>Andy</name></doc>".to_vec())
        .expect("admit modern control source");
    modern_resources
        .admit(STYLESHEET, modern_stylesheet)
        .expect("admit modern control stylesheet");
    let failure = compile_resource(&modern_resources.seal(), STYLESHEET)
        .expect_err("the compatibility-only constructor must not widen modern semantics");
    assert_eq!(failure.code, "FXST1032");
    assert_eq!(failure.category, FailureCategory::Unsupported);
}

#[test]
fn xslt10_template_parameter_names_cannot_be_rebound_in_the_template_body() {
    const SOURCE: &str = "urn:fastxslt:template-parameter-duplicate:source";
    const STYLESHEET: &str = "urn:fastxslt:template-parameter-duplicate:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit duplicate-parameter source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:param name="value" select="1"/><xsl:variable name="value">two</xsl:variable><xsl:value-of select="$value"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit duplicate-parameter stylesheet");

    let failure = compile_resource(&resources.seal(), STYLESHEET)
        .expect_err("a body-local variable cannot rebind a template parameter");
    assert_eq!(failure.code, "FXST0017");
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn xslt10_text_choice_parameter_default_builds_an_invocation_owned_temporary_tree() {
    const SOURCE: &str = "urn:fastxslt:text-choice-parameter:source";
    const STYLESHEET: &str = "urn:fastxslt:text-choice-parameter:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc"/></out></xsl:template><xsl:template match="doc"><xsl:param name="choice"><xsl:choose><xsl:when test="item='X'">24</xsl:when><xsl:when test="item='Y'">25</xsl:when><xsl:otherwise>32</xsl:otherwise></xsl:choose></xsl:param><xsl:value-of select="$choice"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><item>Y</item></doc>".to_vec())
        .expect("admit text-choice source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit text-choice stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 text-only choice parameter default");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("text-choice-parameter", "result", SOURCE))
        .expect("admit text-choice request");

    let results = execute_transform_set(builder.seal())
        .expect("execute XSLT 1.0 text-only choice parameter default");
    assert_eq!(
        results.by_request["text-choice-parameter"].serialized,
        "<out>25</out>"
    );

    let modern = stylesheet
        .windows(b"version=\"1.0\"".len())
        .position(|window| window == b"version=\"1.0\"")
        .expect("stylesheet carries an XSLT 1.0 version");
    let mut modern_stylesheet = stylesheet.to_vec();
    modern_stylesheet[modern + b"version=\"".len()] = b'3';
    let mut modern_resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    modern_resources
        .admit(SOURCE, b"<doc><item>Y</item></doc>".to_vec())
        .expect("admit modern control source");
    modern_resources
        .admit(STYLESHEET, modern_stylesheet)
        .expect("admit modern control stylesheet");
    let failure = compile_resource(&modern_resources.seal(), STYLESHEET)
        .expect_err("the compatibility-only constructor must not widen modern semantics");
    assert_eq!(failure.code, "FXST1032");
    assert_eq!(failure.category, FailureCategory::Unsupported);
}

#[test]
fn xslt10_binary_numeric_parameter_default_retains_a_typed_atomic_value() {
    const SOURCE: &str = "urn:fastxslt:numeric-parameter-default:source";
    const STYLESHEET: &str = "urn:fastxslt:numeric-parameter-default:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:apply-templates select="doc"/></xsl:template><xsl:template match="doc"><xsl:param name="value" select="number(item) + 1"/><out><xsl:value-of select="$value"/><xsl:if test="$value = 6">|typed</xsl:if></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><item>5</item></doc>".to_vec())
        .expect("admit numeric-default source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit numeric-default stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 binary numeric parameter default");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("numeric-parameter-default", "result", SOURCE))
        .expect("admit numeric-default request");

    let results = execute_transform_set(builder.seal())
        .expect("execute XSLT 1.0 binary numeric parameter default");
    assert_eq!(
        results.by_request["numeric-parameter-default"].serialized,
        "<out>6|typed</out>"
    );

    let modern_stylesheet = br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="doc"><xsl:param name="value" select="number(item) + 1"/><xsl:value-of select="$value"/></xsl:template></xsl:stylesheet>"#.to_vec();
    let mut modern_resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    modern_resources
        .admit(SOURCE, b"<doc><item>5</item></doc>".to_vec())
        .expect("admit modern numeric-default source");
    modern_resources
        .admit(STYLESHEET, modern_stylesheet)
        .expect("admit modern numeric-default stylesheet");
    let failure = compile_resource(&modern_resources.seal(), STYLESHEET)
        .expect_err("the XSLT 1.0 number conversion must not widen modern semantics");
    assert_eq!(failure.code, "FXST1032");
    assert_eq!(failure.category, FailureCategory::Unsupported);
}
