use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn wildcard_attribute_presence_patterns_share_source_and_temporary_semantics() {
    const SOURCE: &str = "urn:fastxslt:wildcard-attribute-pattern:source";
    const STYLESHEET: &str = "urn:fastxslt:wildcard-attribute-pattern:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="temporary"><item marked="yes" val="04">117.0</item><item>0</item></xsl:variable>
        <xsl:template match="/"><out><xsl:apply-templates select="doc/*"/><xsl:apply-templates select="$temporary/item" mode="temporary"/><value><xsl:apply-templates select="doc/*" mode="value"/></value><node><xsl:apply-templates select="doc/node()" mode="node"/></node><temporary-node><xsl:apply-templates select="$temporary/item" mode="node"/></temporary-node><number><xsl:apply-templates select="doc/*" mode="number"/></number><attribute-number><xsl:apply-templates select="$temporary/item" mode="attribute-number"/></attribute-number><named-source><xsl:apply-templates select="doc/item" mode="named-source"/></named-source><named-temporary><xsl:apply-templates select="$temporary/item" mode="named-temporary"/></named-temporary></out></xsl:template>
        <xsl:template match="*[@marked]"><source/></xsl:template>
        <xsl:template match="item"/>
        <xsl:template match="*[@marked]" mode="temporary"><temporary/></xsl:template>
        <xsl:template match="item" mode="temporary"/>
        <xsl:template match="*[@marked='yes']" mode="value"><hit/></xsl:template>
        <xsl:template match="*" mode="value"/>
        <xsl:template match="node()[@marked]" mode="node"><hit/></xsl:template>
        <xsl:template match="node()" mode="node"/>
        <xsl:template match="*[.=117]" mode="number"><hit/></xsl:template>
        <xsl:template match="*" mode="number"/>
        <xsl:template match="*[@val=4]" mode="attribute-number"><hit/></xsl:template>
        <xsl:template match="*" mode="attribute-number"/>
        <xsl:template match="item[@val &gt; 3]" mode="named-source"><hit/></xsl:template>
        <xsl:template match="item" mode="named-source"/>
        <xsl:template match="item[@val &gt; 3]" mode="named-temporary"><hit/></xsl:template>
        <xsl:template match="item" mode="named-temporary"/>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><item marked=\"yes\" val=\"04\">117.0</item><item>0</item></doc>".to_vec(),
        )
        .expect("admit wildcard attribute source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit wildcard attribute stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile wildcard attribute-presence patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("wildcard-attribute", "result", SOURCE))
        .expect("admit wildcard attribute request");

    let results = execute_transform_set(builder.seal())
        .expect("execute wildcard attribute-presence patterns");
    assert_eq!(
        results.by_request["wildcard-attribute"].serialized,
        "<out><source></source><temporary></temporary><value><hit></hit></value><node><hit></hit></node><temporary-node><hit></hit></temporary-node><number><hit></hit></number><attribute-number><hit></hit></attribute-number><named-source><hit></hit></named-source><named-temporary><hit></hit></named-temporary></out>"
    );
}

#[test]
fn two_attribute_value_patterns_share_source_and_temporary_semantics() {
    const SOURCE: &str = "urn:fastxslt:two-attribute-pattern:source";
    const STYLESHEET: &str = "urn:fastxslt:two-attribute-pattern:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="temporary"><foo a="x" b="y"/><foo a="x" b="n"/></xsl:variable>
        <xsl:template match="/"><out><xsl:apply-templates select="doc/foo"/><xsl:apply-templates select="$temporary/foo" mode="temporary"/></out></xsl:template>
        <xsl:template match="foo[@a='x'][@b='y']"><source/></xsl:template>
        <xsl:template match="foo"/>
        <xsl:template match="foo[@a='x' and @b='y']" mode="temporary"><temporary/></xsl:template>
        <xsl:template match="foo" mode="temporary"/>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><foo a=\"x\" b=\"y\"/><foo a=\"x\" b=\"n\"/></doc>".to_vec(),
        )
        .expect("admit two-attribute source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit two-attribute stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile two-attribute value patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("two-attribute", "result", SOURCE))
        .expect("admit two-attribute request");

    let results =
        execute_transform_set(builder.seal()).expect("execute two-attribute value patterns");
    assert_eq!(
        results.by_request["two-attribute"].serialized,
        "<out><source></source><temporary></temporary></out>"
    );
}

#[test]
fn namespace_aware_attribute_patterns_dispatch_expanded_names() {
    const SOURCE: &str = "urn:fastxslt:namespace-attribute-pattern:source";
    const STYLESHEET: &str = "urn:fastxslt:namespace-attribute-pattern:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:test" exclude-result-prefixes="p">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:apply-templates select="doc/*"/><attributes><xsl:apply-templates select="doc/*/@*" mode="attributes"/></attributes></out></xsl:template>
        <xsl:template match="p:book[@style='leather']"><book/></xsl:template>
        <xsl:template match="*"/>
        <xsl:template match="@p:*" mode="attributes"><namespaced/></xsl:template>
        <xsl:template match="@*" mode="attributes"/>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc xmlns:p=\"urn:test\"><p:book style=\"leather\" p:code=\"x\"/></doc>".to_vec(),
        )
        .expect("admit namespace-aware attribute source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit namespace-aware attribute stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile namespace-aware attribute patterns");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("namespace-attribute", "result", SOURCE))
        .expect("admit namespace-aware attribute request");

    let results =
        execute_transform_set(builder.seal()).expect("execute namespace-aware attribute patterns");
    assert_eq!(
        results.by_request["namespace-attribute"].serialized,
        "<out><book></book><attributes><namespaced></namespaced></attributes></out>"
    );
}

#[test]
fn attribute_threshold_patterns_use_xpath_string_conversion_on_both_trees() {
    const SOURCE: &str = "urn:fastxslt:threshold:source";
    const SHEET: &str = "urn:fastxslt:threshold:sheet";
    let items =
        r#"<v n="&#x9;17.5&#xD;"/><v n="&#xA0;18"/><v n="18&#xA0;"/><v n="17"/><v n="+19"/><v/>"#;
    let stylesheet = format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:variable name="temporary">{items}</xsl:variable>
        <xsl:template match="/"><xsl:apply-templates select="doc/v"/>|<xsl:apply-templates select="$temporary/v"/></xsl:template>
        <xsl:template match="v[@n &gt; 17]">Y</xsl:template>
        <xsl:template match="v">N</xsl:template>
    </xsl:stylesheet>"#
    );
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8192, 16384));
    resources
        .admit(SOURCE, format!("<doc>{items}</doc>").into_bytes())
        .unwrap();
    resources.admit(SHEET, stylesheet.into_bytes()).unwrap();
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, SHEET).unwrap();
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4096));
    builder.add(request("threshold", "result", SOURCE)).unwrap();
    let results = execute_transform_set(builder.seal()).unwrap();
    assert_eq!(results.by_request["threshold"].serialized, "YNNNNN|YNNNNN");
}
