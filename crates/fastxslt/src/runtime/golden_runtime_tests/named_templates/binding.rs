use super::{
    BTreeMap, Document, ExpandedName, InvocationControl, MultipleMatchPolicy, ParseLimits,
    ResourceLimits, ResourceSetBuilder, ResultNode, TransformSetBuilder, WhitespaceRepresentation,
    compile_resource, execute_program, execute_program_with_parameters_using,
    execute_transform_set, parse_document, policy, request, serialize_xml,
};

#[test]
fn xslt10_template_parameter_default_observes_the_call_context_local_name() {
    const SOURCE: &str = "urn:fastxslt:xslt10-param-context-name:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-param-context-name:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/item"/></out></xsl:template><xsl:template match="item"><xsl:call-template name="report"/></xsl:template><xsl:template name="report"><xsl:param name="kind" select="local-name(.)"/><xsl:value-of select="$kind"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><item/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile context-local-name parameter default");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-param-context-name", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("execute context-local-name parameter default");

    assert_eq!(
        results.by_request["xslt10-param-context-name"].serialized,
        "<out>item</out>"
    );
}

#[test]
fn named_template_parameters_apply_defaults_and_atomic_select_arguments() {
    const SOURCE: &str = "urn:fastxslt:named-template-parameters:source";
    const STYLESHEET: &str = "urn:fastxslt:named-template-parameters:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<doc><author><last-name>A</last-name></author></doc>".to_vec(),
        )
        .expect("admit parameter source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:call-template name="emit"/><xsl:call-template name="emit"><xsl:with-param name="value" select="7"/></xsl:call-template><xsl:call-template name="emit"><xsl:with-param name="value" select="'literal'"/></xsl:call-template><xsl:call-template name="emit"><xsl:with-param name="value" select="true()"/></xsl:call-template><xsl:call-template name="emit"><xsl:with-param name="value" select="position()"/></xsl:call-template><xsl:call-template name="emit"><xsl:with-param name="value" select="last()"/></xsl:call-template><xsl:variable name="authors" select="doc/author"/><xsl:call-template name="emit"><xsl:with-param name="value" select="$authors/last-name"/></xsl:call-template></out></xsl:template><xsl:template name="emit">
                <xsl:param name="value" select="5"/>
                <xsl:value-of select="$value"/>
            </xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit parameter stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile parameter stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("parameters", "parameters-result", SOURCE))
        .expect("admit parameter request");

    let results = execute_transform_set(builder.seal()).expect("execute parameter calls");

    assert_eq!(
        results.by_request["parameters"].serialized,
        "<out>57literaltrue11A</out>"
    );
}

#[test]
fn xslt10_content_built_parameter_variables_have_constructor_local_scope() {
    const SOURCE: &str = "urn:fastxslt:content-parameter-scope:source";
    const STYLESHEET: &str = "urn:fastxslt:content-parameter-scope:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit content-parameter-scope source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="test">Outer</xsl:variable><xsl:template match="/"><xsl:call-template name="emit"><xsl:with-param name="value"><xsl:variable name="test">Test</xsl:variable><xsl:value-of select="$test"/></xsl:with-param></xsl:call-template><xsl:value-of select="$test"/></xsl:template><xsl:template name="emit"><xsl:param name="value"/><foo><xsl:copy-of select="$value"/></foo></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit content-parameter-scope stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile content parameter with a local text-tree variable");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("content-parameter-scope", "result", SOURCE))
        .expect("admit content-parameter-scope request");

    let results = execute_transform_set(builder.seal())
        .expect("execute content parameter with a local text-tree variable");
    assert_eq!(
        results.by_request["content-parameter-scope"].serialized,
        "<foo>Test</foo>Outer"
    );
}

#[test]
fn xslt10_template_parameter_defaults_preserve_source_nodes_and_sequential_scope() {
    const SOURCE: &str = "urn:fastxslt:template-parameter-defaults:source";
    const STYLESHEET: &str = "urn:fastxslt:template-parameter-defaults:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item id=\"first\"/><item id=\"second\"/></doc>".to_vec(),
        )
        .expect("admit template-parameter-default source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/item"/></out></xsl:template><xsl:template match="item"><xsl:param name="selected" select="@id"/><xsl:param name="dependent" select="$selected"/><matched><xsl:value-of select="$dependent"/></matched><xsl:call-template name="named"/></xsl:template><xsl:template name="named"><xsl:param name="selected" select="@id"/><xsl:param name="dependent" select="$selected"/><named><xsl:value-of select="$dependent"/></named></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit template-parameter-default stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile source-context and dependent template parameter defaults");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("template-parameter-defaults", "result", SOURCE))
        .expect("admit template-parameter-default request");

    let results = execute_transform_set(builder.seal())
        .expect("execute source-context and dependent template parameter defaults");
    assert_eq!(
        results.by_request["template-parameter-defaults"].serialized,
        "<out><matched>first</matched><named>first</named><matched>second</matched><named>second</named></out>"
    );
}

#[test]
fn node_template_parameter_shadows_same_named_global_atomic_in_both_frame_paths() {
    const SOURCE: &str = "urn:fastxslt:parameter-shadow:source";
    const STYLESHEET: &str = "urn:fastxslt:parameter-shadow:stylesheet";
    let source_bytes = b"<doc><a>node</a></doc>";
    let stylesheet = br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:variable name="value">global</xsl:variable><xsl:template match="/"><xsl:call-template name="emit"><xsl:with-param name="value" select="doc/a"/></xsl:call-template></xsl:template><xsl:template name="emit"><xsl:param name="value" select="0"/><out><xsl:value-of select="$value"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, source_bytes.to_vec())
        .expect("admit parameter-shadow source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit parameter-shadow stylesheet");
    let program = compile_resource(&resources.seal(), STYLESHEET)
        .expect("compile parameter-shadow stylesheet");
    let parsed = parse_document(
        SOURCE,
        source_bytes,
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .expect("parse parameter-shadow source");
    let source = Document::from_parsed(parsed).expect("prepare parameter-shadow source");

    for mut control in [
        InvocationControl::unbounded(),
        InvocationControl::unbounded().with_complete_atomic_frame_clones(),
    ] {
        let result = execute_program_with_parameters_using(
            &program,
            &source,
            &BTreeMap::new(),
            MultipleMatchPolicy::UseLast,
            "parameter-shadow",
            WhitespaceRepresentation::VisibilityView,
            None,
            None,
            &mut control,
        )
        .expect("execute parameter-shadow stylesheet");
        assert_eq!(
            result.children,
            [ResultNode::Element {
                name: ExpandedName {
                    namespace: None,
                    local: "out".to_owned(),
                },
                namespaces: Vec::new().into(),
                attributes: Vec::new(),
                children: vec![ResultNode::Text("node".to_owned())],
            }]
        );
    }
}

#[test]
fn xslt10_named_call_ignores_undeclared_arguments_and_retains_global_fallback() {
    let source = parse_document(
        "memory:ignored-argument.xml",
        b"<doc/>",
        ParseLimits {
            max_events: 8,
            max_depth: 4,
        },
    )
    .expect("source should parse");
    let source = Document::from_parsed(source).expect("source XDM should build");
    let stylesheet = parse_document(
        "memory:ignored-argument.xsl",
        br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
          <xsl:output omit-xml-declaration="yes"/>
          <xsl:param name="test" select="'global'"/>
          <xsl:template match="/"><out><xsl:call-template name="target"><xsl:with-param name="test" select="'local'"/></xsl:call-template></out></xsl:template>
          <xsl:template name="target"><xsl:choose><xsl:when test="$test = 'global'">global</xsl:when><xsl:otherwise>local</xsl:otherwise></xsl:choose></xsl:template>
        </xsl:stylesheet>"#,
        ParseLimits {
            max_events: 64,
            max_depth: 12,
        },
    )
    .expect("stylesheet should parse");
    let stylesheet = Document::from_parsed(stylesheet).expect("stylesheet XDM should build");
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&stylesheet)
        .expect("undeclared argument should be ignored");

    let result = execute_program(
        &program,
        &source,
        "ignored-argument-request",
        &mut InvocationControl::unbounded(),
    )
    .expect("global comparison should execute");
    let serialized = serialize_xml(
        &result,
        &program.output,
        "ignored-argument-request",
        4_096,
        &mut InvocationControl::unbounded(),
    )
    .expect("result should serialize");

    assert_eq!(serialized, "<out>global</out>");
}
