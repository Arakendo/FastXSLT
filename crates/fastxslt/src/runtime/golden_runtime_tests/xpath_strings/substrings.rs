use super::{
    FailureCategory, ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_substring_converts_a_global_temporary_tree_to_string() {
    const SOURCE: &str = "urn:fastxslt:xslt10-global-tree-substring:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-global-tree-substring:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:variable name="value">Some text</xsl:variable><xsl:template match="/"><xsl:value-of select="substring($value, 1, 4)"/>|<xsl:value-of select="substring($value, 6)"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit global-tree substring source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit global-tree substring stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile XSLT 1.0 global-tree substring");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-tree-substring", "result", SOURCE))
        .expect("admit global-tree substring request");

    let results = execute_transform_set(builder.seal()).expect("execute global-tree substring");
    assert_eq!(
        results.by_request["global-tree-substring"].serialized,
        "Some|text"
    );
}

#[test]
fn modern_variable_substring_composition_remains_unsupported() {
    const STYLESHEET: &str = "urn:fastxslt:modern-variable-substring:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 4_096, 8_192));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:param name="value" select="'alpha/beta'"/><xsl:template match="/"><xsl:value-of select="substring-before($value, '/')"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();

    let failure = compile_resource(&snapshot, STYLESHEET)
        .expect_err("modern variable string-function composition remains unsupported");

    assert_eq!(failure.category, FailureCategory::Unsupported);
}

#[test]
fn xslt10_substring_preserves_non_finite_numeric_rules() {
    const SOURCE: &str = "urn:fastxslt:xslt10-non-finite-substring:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-non-finite-substring:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/">[<xsl:value-of select="substring('12345', 0 div 0, 3)"/>]|[<xsl:value-of select="substring('12345', 1, 0 div 0)"/>]|[<xsl:value-of select="substring('12345', -42, 1 div 0)"/>]|[<xsl:value-of select="substring('12345', -1 div 0, 1 div 0)"/>]</xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XPath 1.0 non-finite substring calls");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("non-finite-substring", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute non-finite substrings");
    assert_eq!(
        results.by_request["non-finite-substring"].serialized,
        "[]|[]|[12345]|[]"
    );
}
