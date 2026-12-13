use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xpath10_non_finite_literal_division_is_selected_at_compilation() {
    const SOURCE: &str = "urn:fastxslt:xpath10-non-finite:source";
    const LEGACY: &str = "urn:fastxslt:xpath10-non-finite:legacy";
    const MODERN: &str = "urn:fastxslt:xpath10-non-finite:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="1 div 0"/>|<xsl:value-of select="-1 div 0"/>|<xsl:value-of select="0 div 0"/>|<xsl:value-of select="boolean(1 div 0)"/>|<xsl:value-of select="boolean(0 div 0)"/></xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            LEGACY,
            format!(r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit legacy stylesheet");
    resources
        .admit(
            MODERN,
            format!(r#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{body}</xsl:stylesheet>"#).into_bytes(),
        )
        .expect("admit modern stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, LEGACY).expect("compile XPath 1.0 division");
    compile_resource(&snapshot, MODERN).expect_err("modern decimal division by zero stays invalid");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xpath10-non-finite", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute XPath 1.0 division");
    assert_eq!(
        results.by_request["xpath10-non-finite"].serialized,
        "Infinity|-Infinity|NaN|true|false"
    );
}

#[test]
fn xslt10_variable_division_preserves_non_finite_results() {
    const SOURCE: &str = "urn:fastxslt:variable-division-non-finite:source";
    const STYLESHEET: &str = "urn:fastxslt:variable-division-non-finite:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="positive" select="9"/><xsl:variable name="negative" select="-9"/><xsl:variable name="zero" select="0"/><xsl:template match="/"><out><xsl:value-of select="string($positive div $zero)"/>|<xsl:value-of select="string($negative div $zero)"/>|<xsl:value-of select="$zero div $zero"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, b"<unused/>".to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile variable divisions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("variable-division-non-finite", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute variable divisions");

    assert_eq!(
        results.by_request["variable-division-non-finite"].serialized,
        "<out>Infinity|-Infinity|NaN</out>"
    );
}
