use super::{
    Document, InvocationControl, ParseLimits, ResourceLimits, ResourceSetBuilder,
    TransformSetBuilder, compile_resource, execute_program, execute_transform_set, parse_document,
    policy, request,
};

#[test]
fn xslt10_muenchian_key_group_keeps_the_first_node_for_each_key_value() {
    const SOURCE: &str = "urn:fastxslt:muenchian:source";
    const STYLESHEET: &str = "urn:fastxslt:muenchian:stylesheet";
    const SOURCE_XML: &[u8] =
        b"<doc><town state='AZ'/><town state='CA'/><town state='AZ'/><town state='NY'/><town state='CA'/></doc>";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:key name="places" match="town" use="@state"/><xsl:template match="/"><xsl:for-each select="doc/town[count(. | key('places', @state)[1]) = 1]"><xsl:value-of select="@state"/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, SOURCE_XML.to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let parsed = parse_document(
        SOURCE,
        SOURCE_XML,
        ParseLimits {
            max_events: 32,
            max_depth: 4,
        },
    )
    .expect("parse source");
    let source = Document::from_parsed(parsed).expect("build source XDM");
    let mut indexed_control = InvocationControl::unbounded();
    let indexed = execute_program(&program, &source, "indexed", &mut indexed_control)
        .expect("indexed execution");
    let mut reference_control = InvocationControl::unbounded().without_key_index_cache();
    let reference = execute_program(&program, &source, "reference", &mut reference_control)
        .expect("complete-scan reference execution");
    assert_eq!(indexed.children, reference.children);
    let (builds, _hits, retained_bytes) = indexed_control.key_index_cache_observation();
    assert_eq!(builds, 1);
    assert!(retained_bytes > 0);
    assert_eq!(reference_control.key_index_cache_observation(), (0, 0, 0));

    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("muenchian", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(results.by_request["muenchian"].serialized, "AZ|CA|NY|");
}

#[test]
fn xslt10_muenchian_key_group_evaluates_concat_lookup_from_each_candidate_focus() {
    const SOURCE: &str = "urn:fastxslt:muenchian-concat:source";
    const STYLESHEET: &str = "urn:fastxslt:muenchian-concat:stylesheet";
    const SOURCE_XML: &[u8] = b"<doc><row name='first'><plan>basic</plan><business>west</business></row><row name='duplicate'><plan>basic</plan><business>west</business></row><row name='second'><plan>premium</plan><business>west</business></row><row name='other'><plan>basic</plan><business>east</business></row></doc>";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:key name="businesses" match="row" use="business"/><xsl:key name="plans" match="row" use="concat(plan, ':', business)"/><xsl:template match="/"><xsl:for-each select="key('businesses', 'west')[count(. | key('plans', concat(plan, ':', business))[1]) = 1]"><xsl:value-of select="@name"/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 16_384, 32_768));
    resources
        .admit(SOURCE, SOURCE_XML.to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let parsed = parse_document(
        SOURCE,
        SOURCE_XML,
        ParseLimits {
            max_events: 64,
            max_depth: 5,
        },
    )
    .expect("parse source");
    let source = Document::from_parsed(parsed).expect("build source XDM");
    let mut indexed_control = InvocationControl::unbounded();
    let indexed = execute_program(&program, &source, "indexed", &mut indexed_control)
        .expect("indexed execution");
    let mut reference_control = InvocationControl::unbounded().without_key_index_cache();
    let reference = execute_program(&program, &source, "reference", &mut reference_control)
        .expect("complete-scan reference execution");
    assert_eq!(indexed.children, reference.children);

    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("muenchian-concat", "result", SOURCE))
        .expect("admit request");
    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["muenchian-concat"].serialized,
        "first|second|"
    );
}

#[test]
fn xslt10_generate_id_muenchian_group_keeps_the_first_node_for_each_key_value() {
    const SOURCE: &str = "urn:fastxslt:generate-id-muenchian:source";
    const STYLESHEET: &str = "urn:fastxslt:generate-id-muenchian:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:key name="places" match="town" use="@state"/><xsl:template match="/"><xsl:for-each select="doc/town[generate-id() = generate-id(key('places', @state)[1])]"><xsl:value-of select="@state"/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><town state='AZ'/><town state='CA'/><town state='AZ'/><town state='NY'/><town state='CA'/></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("generate-id-muenchian", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["generate-id-muenchian"].serialized,
        "AZ|CA|NY|"
    );
}
