use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_contains_converts_two_variable_operands() {
    const SOURCE: &str = "urn:fastxslt:contains-variable-operands:source";
    const STYLESHEET: &str = "urn:fastxslt:contains-variable-operands:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc>AB-CY-DE</doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:variable name="find" select="'CY'"/><xsl:template match="/"><xsl:variable name="node" select="doc"/><xsl:value-of select="contains($node,$find)"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile variable contains expression");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("contains-variable-operands", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute variable contains expression");
    assert_eq!(
        results.by_request["contains-variable-operands"].serialized,
        "true"
    );
}

#[test]
fn xslt10_binary_string_functions_convert_first_path_node() {
    const SOURCE: &str = "urn:fastxslt:xslt10-path-string-functions:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-path-string-functions:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:variable name="suffix" select="'!'"/>
        <xsl:template match="doc"><xsl:value-of select="starts-with(value, 'alpha')"/>|<xsl:value-of select="contains(value, '/beta')"/>|<xsl:value-of select="contains(value, needle)"/>|<xsl:value-of select="contains(needle, value)"/>|<xsl:value-of select="substring-before(value, '/')"/>|<xsl:value-of select="substring-after(value, '/')"/>|<xsl:value-of select="contains(missing, '')"/>|<xsl:value-of select="substring(value, 2, 4)"/>|<xsl:value-of select="substring(value, 2.5, 3.6)"/>|<xsl:value-of select="substring(missing, 1)"/>|<xsl:value-of select="translate(value, 'a/', 'A-')"/>|<xsl:value-of select="translate(value, 'ab', 'X')"/>|<xsl:value-of select="concat(first, '-', second, 34, missing, $suffix)"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><value>alpha/beta</value><value>ignored</value><needle>beta</needle><needle>alpha</needle><first>A</first><second>B</second></doc>".to_vec(),
        )
        .expect("admit path string-function source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit path string-function stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile path string functions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-path-string-functions", "result", SOURCE))
        .expect("admit path string-function request");

    let results = execute_transform_set(builder.seal()).expect("execute path string functions");
    assert_eq!(
        results.by_request["xslt10-path-string-functions"].serialized,
        "true|true|true|false|alpha|beta|true|lpha|pha/||AlphA-betA|XlphX/etX|A-B34!"
    );
}

#[test]
fn xslt10_binary_string_functions_convert_variable_values() {
    const SOURCE: &str = "urn:fastxslt:xslt10-variable-string-functions:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-variable-string-functions:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:variable name="value"><xsl:text>alpha/beta</xsl:text></xsl:variable><xsl:value-of select="starts-with($value, 'alpha')"/>|<xsl:value-of select="contains($value, '/b')"/>|<xsl:value-of select="substring-before($value, '/')"/>|<xsl:value-of select="substring-after($value, '/')"/>|<xsl:value-of select="substring-before($value, '')"/>|<xsl:value-of select="substring-after($value, '')"/><xsl:if test="string-length($value)">|nonempty</xsl:if></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit variable string-function source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit variable string-function stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 variable string functions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("variable-string-functions", "result", SOURCE))
        .expect("admit variable string-function request");

    let results = execute_transform_set(builder.seal()).expect("execute variable string functions");
    assert_eq!(
        results.by_request["variable-string-functions"].serialized,
        "true|true|alpha|beta||alpha/beta|nonempty"
    );
}

#[test]
fn xslt10_node_set_string_functions_use_the_first_node_in_document_order() {
    const SOURCE: &str = "urn:fastxslt:xslt10-first-node-functions:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-first-node-functions:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:example"><p:item> first </p:item><item>second</item></doc>"#
                .to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example"><xsl:output method="text"/><xsl:variable name="temporary">This   is   a   test</xsl:variable><xsl:template match="/"><xsl:value-of select="name(doc/*)"/>|<xsl:value-of select="local-name(doc/*)"/>|<xsl:value-of select="namespace-uri(doc/*)"/>|<xsl:value-of select="string(doc/*)"/>|<xsl:value-of select="normalize-space(doc/*)"/>|<xsl:value-of select="normalize-space($temporary)"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile XSLT 1.0 functions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-first-node", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute XSLT 1.0 functions");

    assert_eq!(
        results.by_request["xslt10-first-node"].serialized,
        "p:item|item|urn:example| first |first|This is a test"
    );
}
