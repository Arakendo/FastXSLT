use super::{
    FailureCategory, ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_format_number_converts_local_source_node_variables() {
    const SOURCE: &str = "urn:fastxslt:format-number-source-variable:source";
    const STYLESHEET: &str = "urn:fastxslt:format-number-source-variable:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br##"<doc><case number="1234.5" pattern="#,##0.00"/><case number="9999999999999999999999999999999999999999999999999999999999999999999999" pattern="0"/></doc>"##.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc/case"><xsl:variable name="number" select="@number"/><xsl:variable name="pattern" select="@pattern"/><xsl:value-of select="format-number($number, $pattern)"/><xsl:text>|</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile format-number source-node variables");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("format-number-source-variable", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute format-number source-node variables");
    assert_eq!(
        results.by_request["format-number-source-variable"].serialized,
        format!("1,234.50|1{}|", "0".repeat(70))
    );
}

#[test]
fn format_number_reports_invalid_picture_grammar_separately_from_unsupported_work() {
    const SOURCE: &str = "urn:fastxslt:invalid-format-number-picture:source";
    const STYLESHEET: &str = "urn:fastxslt:invalid-format-number-picture:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="format-number(0, '#.#0')"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile invalid dynamic picture probe");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("invalid-format-number-picture", "result", SOURCE))
        .expect("admit request");

    let failure = execute_transform_set(builder.seal()).expect_err("picture must be invalid");
    assert_eq!(failure.code, "XTDE1310");
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn xslt10_format_number_rejects_a_currency_sign_selected_from_the_source() {
    const SOURCE: &str = "urn:fastxslt:currency-picture:source";
    const STYLESHEET: &str = "urn:fastxslt:currency-picture:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br#"<doc><case number="1234.5" pattern="&#xA4;#,##0.00"/></doc>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc/case"><xsl:variable name="number" select="@number"/><xsl:variable name="pattern" select="@pattern"/><xsl:value-of select="format-number($number, $pattern)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile dynamic currency picture probe");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("currency-picture", "result", SOURCE))
        .expect("add currency-picture request");

    let failure = execute_transform_set(builder.seal()).expect_err("currency picture must fail");
    assert_eq!(failure.code, "XTDE1310");
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn xslt10_format_number_converts_first_nodes_selected_by_child_paths() {
    const SOURCE: &str = "urn:fastxslt:format-number-child-paths:source";
    const STYLESHEET: &str = "urn:fastxslt:format-number-child-paths:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br"<doc><number>1234.5</number><picture>#,##0.00</picture></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc"><xsl:value-of select="format-number(number, picture)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile format-number child-path operands");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("format-number-child-paths", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute format-number child-path operands");
    assert_eq!(
        results.by_request["format-number-child-paths"].serialized,
        "1,234.50"
    );
}

#[test]
fn xslt10_format_number_resolves_a_variable_named_decimal_format() {
    const SOURCE: &str = "urn:fastxslt:format-number-dynamic-format:source";
    const STYLESHEET: &str = "urn:fastxslt:format-number-dynamic-format:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br##"<doc><case number="1234.5" pattern="#.##0,00"/></doc>"##.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:decimal-format name="european" decimal-separator="," grouping-separator="."/><xsl:variable name="format">european</xsl:variable><xsl:template match="/"><xsl:for-each select="doc/case"><xsl:variable name="number" select="@number"/><xsl:variable name="picture" select="@pattern"/><xsl:value-of select="format-number($number, $picture, $format)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile variable named decimal-format selection");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("format-number-dynamic-format", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal())
        .expect("execute variable named decimal-format selection");
    assert_eq!(
        results.by_request["format-number-dynamic-format"].serialized,
        "1.234,50"
    );
}

#[test]
fn xslt10_number_converts_the_formatted_string_value() {
    const SOURCE: &str = "urn:fastxslt:number-format-number:source";
    const STYLESHEET: &str = "urn:fastxslt:number-format-number:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="format-number(-1234.5, '###0.00 ')"/><xsl:text>|</xsl:text><xsl:value-of select="number(format-number(-1234.5, '###0.00 '))"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile formatted-number conversion");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-format-number", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute formatted conversion");
    assert_eq!(
        results.by_request["number-format-number"].serialized,
        "-1234.50 |-1234.5"
    );
}
