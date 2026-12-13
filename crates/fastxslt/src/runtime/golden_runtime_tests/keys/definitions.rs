use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_literal_key_lookup_scans_composed_definitions_in_document_order() {
    const SOURCE: &str = "urn:fastxslt:key-lookup:source";
    const STYLESHEET: &str = "urn:fastxslt:key-lookup:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="codes" match="item" use="@code"/><xsl:key name="codes" match="entry" use="@code"/><xsl:template match="/"><out><xsl:value-of select="key('codes', 'b')/@name"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item code='a' name='alpha'/><entry code='b' name='beta'/><item code='b' name='later'/></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-lookup", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["key-lookup"].serialized,
        "<out>beta</out>"
    );
}

#[test]
fn xslt10_key_match_patterns_select_keyed_nodes_and_relative_children() {
    const SOURCE: &str = "urn:fastxslt:key-pattern:source";
    const STYLESHEET: &str = "urn:fastxslt:key-pattern:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:key name="sections" match="section" use="title"/><xsl:template match="/"><xsl:apply-templates select="key('sections', 'Introduction')/p"/><xsl:apply-templates select="key('sections', 'Details')"/></xsl:template><xsl:template match="key('sections', 'Introduction')/p"><xsl:value-of select="."/><xsl:text>|</xsl:text></xsl:template><xsl:template match="key('sections', 'Details')"><xsl:value-of select="p"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><section><title>Introduction</title><p>intro</p></section><section><title>Details</title><p>detail</p></section></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-pattern", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(results.by_request["key-pattern"].serialized, "intro|detail");
}

#[test]
fn xslt10_key_use_path_union_restores_document_order_and_node_identity() {
    const SOURCE: &str = "urn:fastxslt:key-use-union:source";
    const STYLESHEET: &str = "urn:fastxslt:key-use-union:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="coordinates" match="item" use="z | x | x | y"/><xsl:template match="/"><out><xsl:for-each select="key('coordinates', '25')"><xsl:value-of select="@name"/><xsl:text>|</xsl:text></xsl:for-each></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item name='first'><x>25</x><y>1</y><z>25</z></item><item name='second'><x>2</x><y>25</y><z>3</z></item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-use-union", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["key-use-union"].serialized,
        "<out>first|second|</out>"
    );
}

#[test]
fn xslt10_key_lookup_converts_static_numeric_values_and_key_use_numbers() {
    const SOURCE: &str = "urn:fastxslt:key-number:source";
    const STYLESHEET: &str = "urn:fastxslt:key-number:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:key name="constant" match="item" use="'fixed'"/><xsl:key name="numbers" match="item" use="number(q)"/><xsl:template match="/"><xsl:value-of select="key('constant', 'fixed')/@name"/><xsl:text>|</xsl:text><xsl:value-of select="key('numbers', 1.0)/@name"/><xsl:text>|</xsl:text><xsl:value-of select="key('numbers', 1+1)/@name"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item name='one'><q>1</q></item><item name='two'><q>2</q></item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-number", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(results.by_request["key-number"].serialized, "one|one|two");
}

#[test]
fn xslt10_key_use_concat_indexes_each_matched_node_against_its_own_focus() {
    const SOURCE: &str = "urn:fastxslt:key-concat:source";
    const STYLESHEET: &str = "urn:fastxslt:key-concat:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:key name="descriptions" match="item" use="concat(level, ':', team)"/><xsl:template match="/"><xsl:value-of select="key('descriptions', 'gold:west')/@name"/><xsl:text>|</xsl:text><xsl:value-of select="key('descriptions', 'silver:east')/@name"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item name='first'><level>gold</level><team>west</team></item><item name='second'><level>silver</level><team>east</team></item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("key-concat", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(results.by_request["key-concat"].serialized, "first|second");
}

#[test]
fn xslt10_variable_key_name_resolves_with_captured_static_namespaces() {
    const SOURCE: &str = "urn:fastxslt:variable-key-name:source";
    const STYLESHEET: &str = "urn:fastxslt:variable-key-name:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:k="urn:key"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="key-name">k:lookup</xsl:variable><xsl:key name="k:lookup" match="item" use="@code"/><xsl:template match="/"><out><xsl:value-of select="key($key-name, 'selected')"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item code='ignored'>wrong</item><item code='selected'>right</item></doc>"
                .to_vec(),
        )
        .expect("admit variable-key-name source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit variable-key-name stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable key name");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("variable-key-name", "result", SOURCE))
        .expect("admit variable-key-name request");

    let results = execute_transform_set(builder.seal()).expect("execute variable key name");

    assert_eq!(
        results.by_request["variable-key-name"].serialized,
        "<out xmlns:k=\"urn:key\">right</out>"
    );
}

#[test]
fn xslt10_literal_variable_concat_key_name_uses_the_same_runtime_resolution() {
    const SOURCE: &str = "urn:fastxslt:concat-key-name:source";
    const STYLESHEET: &str = "urn:fastxslt:concat-key-name:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="suffix">space</xsl:variable><xsl:key name="keyspace" match="item" use="@code"/><xsl:template match="/"><out><xsl:value-of select="key(concat('key', $suffix), 'selected')"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item code='selected'>right</item></doc>".to_vec(),
        )
        .expect("admit concat-key-name source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit concat-key-name stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile concat key name");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("concat-key-name", "result", SOURCE))
        .expect("admit concat-key-name request");

    let results = execute_transform_set(builder.seal()).expect("execute concat key name");

    assert_eq!(
        results.by_request["concat-key-name"].serialized,
        "<out>right</out>"
    );
}
