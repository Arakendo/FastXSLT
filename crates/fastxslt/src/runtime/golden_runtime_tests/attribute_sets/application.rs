use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_local_attribute_set_obeys_literal_and_computed_overrides() {
    const SOURCE: &str = "urn:fastxslt:local-attribute-set:source";
    const STYLESHEET: &str = "urn:fastxslt:local-attribute-set:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="common"><xsl:attribute name="color">black</xsl:attribute><xsl:attribute name="font-size">14pt</xsl:attribute><xsl:attribute name="weight">bold</xsl:attribute></xsl:attribute-set><xsl:template match="/"><out xsl:use-attribute-sets="common" font-size="10pt"><xsl:attribute name="color">red</xsl:attribute></out></xsl:template></xsl:stylesheet>"#;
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
        .add(request("local-attribute-set", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["local-attribute-set"].serialized,
        "<out font-size=\"10pt\" weight=\"bold\" color=\"red\"></out>"
    );
}

#[test]
fn xslt10_local_attribute_set_applies_to_static_computed_elements() {
    const SOURCE: &str = "urn:fastxslt:computed-element-attribute-set:source";
    const STYLESHEET: &str = "urn:fastxslt:computed-element-attribute-set:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="common"><xsl:attribute name="color">black</xsl:attribute><xsl:attribute name="weight">bold</xsl:attribute></xsl:attribute-set><xsl:template match="/"><xsl:element name="out" use-attribute-sets="common"><xsl:attribute name="color">red</xsl:attribute></xsl:element></xsl:template></xsl:stylesheet>"#;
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
        .add(request("computed-element-attribute-set", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["computed-element-attribute-set"].serialized,
        "<out weight=\"bold\" color=\"red\"></out>"
    );
}

#[test]
fn xslt10_prefixed_computed_element_attribute_set_attribute_is_ignored() {
    const SOURCE: &str = "urn:fastxslt:prefixed-computed-element-attribute-set:source";
    const STYLESHEET: &str = "urn:fastxslt:prefixed-computed-element-attribute-set:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="common"><xsl:attribute name="color">black</xsl:attribute></xsl:attribute-set><xsl:template match="/"><xsl:element name="out" xsl:use-attribute-sets="common"/></xsl:template></xsl:stylesheet>"#;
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
        .add(request("prefixed-attribute-set", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["prefixed-attribute-set"].serialized,
        "<out></out>"
    );
}

#[test]
fn xslt10_prefixed_attribute_set_spelling_is_ignored_on_declarations_and_copy() {
    const SOURCE: &str = "urn:fastxslt:prefixed-attribute-set-instructions:source";
    const STYLESHEET: &str = "urn:fastxslt:prefixed-attribute-set-instructions:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="base"><xsl:attribute name="color">black</xsl:attribute></xsl:attribute-set><xsl:attribute-set name="outer" use-attribute-sets="base" xsl:use-attribute-sets="missing"><xsl:attribute name="weight">bold</xsl:attribute></xsl:attribute-set><xsl:template match="/"><xsl:apply-templates select="doc/item"/></xsl:template><xsl:template match="item"><xsl:copy use-attribute-sets="outer" xsl:use-attribute-sets="missing"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><item/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "prefixed-instruction-attribute-sets",
            "result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["prefixed-instruction-attribute-sets"].serialized,
        "<item color=\"black\" weight=\"bold\"></item>"
    );
}

#[test]
fn xslt10_attribute_set_values_resolve_only_global_variables() {
    const SOURCE: &str = "urn:fastxslt:global-attribute-set-value:source";
    const STYLESHEET: &str = "urn:fastxslt:global-attribute-set-value:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="value" select="'global'"/><xsl:attribute-set name="common"><xsl:attribute name="scope"><xsl:value-of select="$value"/></xsl:attribute></xsl:attribute-set><xsl:template match="/"><xsl:variable name="value" select="'local'"/><out xsl:use-attribute-sets="common"/></xsl:template></xsl:stylesheet>"#;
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
        .add(request("global-attribute-set-value", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["global-attribute-set-value"].serialized,
        "<out scope=\"global\"></out>"
    );
}

#[test]
fn xslt10_attribute_set_value_can_read_the_application_context_string_value() {
    const SOURCE: &str = "urn:fastxslt:context-attribute-set-value:source";
    const STYLESHEET: &str = "urn:fastxslt:context-attribute-set-value:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="context"><xsl:attribute name="value"><xsl:value-of select="."/></xsl:attribute></xsl:attribute-set><xsl:template match="item"><xsl:copy use-attribute-sets="context"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<item>application context</item>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("context-attribute-set-value", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["context-attribute-set-value"].serialized,
        "<item value=\"application context\"></item>"
    );
}

#[test]
fn xslt10_attribute_set_value_can_use_a_variable_free_sequence_constructor() {
    const SOURCE: &str = "urn:fastxslt:sequence-attribute-set-value:source";
    const STYLESHEET: &str = "urn:fastxslt:sequence-attribute-set-value:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="context"><xsl:attribute name="value"><xsl:copy/>after-copy</xsl:attribute></xsl:attribute-set><xsl:template match="item"><out xsl:use-attribute-sets="context"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<item>application context</item>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("sequence-attribute-set-value", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["sequence-attribute-set-value"].serialized,
        "<out value=\"after-copy\"></out>"
    );
}

#[test]
fn xslt10_source_copy_applies_static_attribute_sets_before_explicit_attributes() {
    const SOURCE: &str = "urn:fastxslt:copy-attribute-set:source";
    const STYLESHEET: &str = "urn:fastxslt:copy-attribute-set:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="base"><xsl:attribute name="color">black</xsl:attribute><xsl:attribute name="weight">bold</xsl:attribute></xsl:attribute-set><xsl:template match="/"><xsl:apply-templates select="doc/item"/></xsl:template><xsl:template match="item"><xsl:copy use-attribute-sets="base"><xsl:attribute name="color">red</xsl:attribute></xsl:copy></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><item/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("copy-attribute-set", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["copy-attribute-set"].serialized,
        "<item weight=\"bold\" color=\"red\"></item>"
    );
}

#[test]
fn xslt10_root_copy_exposes_attribute_set_constructors_to_the_parent_result() {
    const SOURCE: &str = "urn:fastxslt:root-copy-attribute-set:source";
    const STYLESHEET: &str = "urn:fastxslt:root-copy-attribute-set:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="root-copy"><xsl:attribute name="kind">document</xsl:attribute></xsl:attribute-set><xsl:template match="/"><out><xsl:copy use-attribute-sets="root-copy"/></out></xsl:template></xsl:stylesheet>"#;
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
        .add(request("root-copy-attribute-set", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["root-copy-attribute-set"].serialized,
        "<out kind=\"document\"></out>"
    );
}
