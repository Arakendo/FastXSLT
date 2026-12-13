use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_id_lookup_is_empty_when_the_parser_admits_no_typed_ids() {
    const SOURCE: &str = "urn:fastxslt:xslt10-id-without-dtd:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-id-without-dtd:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:value-of select="id('c')/@id"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br#"<doc><item id="c"/></doc>"#.to_vec())
        .expect("admit source without a DTD");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile id() lookup");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-id-without-dtd", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["xslt10-id-without-dtd"].serialized,
        "<out></out>"
    );
}

#[test]
fn xslt10_id_path_argument_is_evaluated_before_the_empty_typed_id_lookup() {
    const SOURCE: &str = "urn:fastxslt:xslt10-id-path-without-dtd:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-id-path-without-dtd:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><value><xsl:value-of select="id(doc/ids/@values)/@id"/></value><descendants><xsl:value-of select="id('a')//text()"/></descendants><nodes><xsl:for-each select="id(doc/ids/@values)"><unexpected/></xsl:for-each></nodes></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc><ids values="a b"/><item id="a"/><item id="b"/></doc>"#.to_vec(),
        )
        .expect("admit source without typed IDs");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile path-valued id() lookup");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-id-path-without-dtd", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["xslt10-id-path-without-dtd"].serialized,
        "<out><value></value><descendants></descendants><nodes></nodes></out>"
    );
}

#[test]
fn xslt10_id_variable_argument_uses_the_xslt10_scalar_conversion_path() {
    const SOURCE: &str = "urn:fastxslt:xslt10-id-variable-without-dtd:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-id-variable-without-dtd:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="ids" select="'a b'"/><xsl:template match="/"><out><xsl:for-each select="id($ids)"><unexpected/></xsl:for-each><xsl:value-of select="count(id($ids))"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc><item id="a"/><item id="b"/></doc>"#.to_vec(),
        )
        .expect("admit source without typed IDs");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable-valued id()");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-id-variable", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute variable-valued id()");

    assert_eq!(
        results.by_request["xslt10-id-variable"].serialized,
        "<out>0</out>"
    );
}
