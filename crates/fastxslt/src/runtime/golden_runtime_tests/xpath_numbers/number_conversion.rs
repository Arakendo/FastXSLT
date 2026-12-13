use super::{
    FailureCategory, ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xpath10_string_of_context_number_is_selected_at_compilation() {
    const SOURCE: &str = "urn:fastxslt:xpath10-string-number:source";
    const LEGACY: &str = "urn:fastxslt:xpath10-string-number:legacy";
    const MODERN: &str = "urn:fastxslt:xpath10-string-number:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc/number"/></xsl:template><xsl:template match="number"><xsl:value-of select="string(number(.))"/>|<xsl:value-of select="string(-1 * number(.))"/></xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc><number>0.0040</number></doc>".to_vec())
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
    let program = compile_resource(&snapshot, LEGACY).expect("compile XPath 1.0 string(number(.))");
    compile_resource(&snapshot, MODERN)
        .expect_err("modern nested conversion stays outside the slice");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xpath10-string-number", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute XPath 1.0 string(number(.))");
    assert_eq!(
        results.by_request["xpath10-string-number"].serialized,
        "0.004|-0.004"
    );
}

#[test]
fn xpath10_context_number_nan_test_is_selected_at_compilation() {
    const SOURCE: &str = "urn:fastxslt:xpath10-context-number-nan:source";
    const LEGACY: &str = "urn:fastxslt:xpath10-context-number-nan:legacy";
    const MODERN: &str = "urn:fastxslt:xpath10-context-number-nan:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="doc/number"/></xsl:template><xsl:template match="number"><xsl:if test="string(number(.))='NaN'">invalid</xsl:if>/<xsl:if test="contains(number(.),'NaN')">invalid</xsl:if>|</xsl:template>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br"<doc><number>253</number><number>sd12</number><number>2.25.25</number></doc>"
                .to_vec(),
        )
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
    let program = compile_resource(&snapshot, LEGACY).expect("compile XPath 1.0 context NaN test");
    compile_resource(&snapshot, MODERN).expect_err("modern nested conversion stays rejected");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xpath10-context-number-nan", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute XPath 1.0 context NaN test");
    assert_eq!(
        results.by_request["xpath10-context-number-nan"].serialized,
        "/|invalid/invalid|invalid/invalid|"
    );
}

#[test]
fn xpath_number_conversion_handles_finite_and_nan_results() {
    const SOURCE: &str = "urn:fastxslt:number-conversion:source";
    const STYLESHEET: &str = "urn:fastxslt:number-conversion:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            br"<doc><n>04.2500</n><invalid>not-a-number</invalid></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="number(2)"/>|<xsl:value-of select="number('003.500')"/>|<xsl:value-of select="number(-0)"/>|<xsl:value-of select="number(doc/n)"/>|<xsl:value-of select="number(doc/missing)"/>|<xsl:value-of select="number(doc/invalid)"/>|<xsl:value-of select="number()"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile finite number conversions");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-conversion", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute number conversions");
    assert_eq!(
        results.by_request["number-conversion"].serialized,
        "2|3.5|0|4.25|NaN|NaN|NaN"
    );
}

#[test]
fn xpath_number_path_rejects_more_than_one_node() {
    const SOURCE: &str = "urn:fastxslt:number-many:source";
    const STYLESHEET: &str = "urn:fastxslt:number-many:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc><n>1</n><n>2</n></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:value-of select="number(doc/n)"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile number path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("number-many", "result", SOURCE))
        .expect("admit request");

    let failure = execute_transform_set(builder.seal()).expect_err("cardinality must be enforced");
    assert_eq!(failure.code, "XPTY0004");
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn xslt10_global_number_uses_first_node_conversion() {
    const SOURCE: &str = "urn:fastxslt:global-number-path:source";
    const STYLESHEET: &str = "urn:fastxslt:global-number-path:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="value" select="number(//number)"/><xsl:template match="/"><out><xsl:value-of select="$value"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<root><number>12</number><number>99</number></root>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile global number path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-number-path", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute global number path");

    assert_eq!(
        results.by_request["global-number-path"].serialized,
        "<out>12</out>"
    );
}

#[test]
fn xpath10_static_string_number_round_trip_is_selected_at_compilation() {
    const SOURCE: &str = "urn:fastxslt:xpath10-static-string-number:source";
    const LEGACY: &str = "urn:fastxslt:xpath10-static-string-number:legacy";
    const MODERN: &str = "urn:fastxslt:xpath10-static-string-number:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="/"><xsl:if test="string(number(0.047025229999999994)) = string(number(0.04702523))">same</xsl:if><xsl:value-of select="string(number(0.047025229999999994))"/>|<xsl:value-of select="string(number(0.04702523))"/></xsl:template>"#;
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
    let program =
        compile_resource(&snapshot, LEGACY).expect("compile XPath 1.0 static string(number())");
    compile_resource(&snapshot, MODERN)
        .expect_err("modern static string(number()) stays outside the private slice");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xpath10-static-string-number", "result", SOURCE))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute XPath 1.0 static string(number())");
    assert_eq!(
        results.by_request["xpath10-static-string-number"].serialized,
        "0.047025229999999994|0.04702523"
    );
}

#[test]
fn xpath10_number_over_static_string_conversion_is_version_selected() {
    const SOURCE: &str = "urn:fastxslt:xpath10-nested-string-number:source";
    const LEGACY: &str = "urn:fastxslt:xpath10-nested-string-number:legacy";
    const MODERN: &str = "urn:fastxslt:xpath10-nested-string-number:modern";
    let body = r#"<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="number(string(1.0)) = 1"/></xsl:template>"#;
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
    let program = compile_resource(&snapshot, LEGACY).expect("compile XPath 1.0 nested conversion");
    compile_resource(&snapshot, MODERN)
        .expect_err("modern nested conversion remains outside slice");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("nested-string-number", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute nested conversion");
    assert_eq!(
        results.by_request["nested-string-number"].serialized,
        "true"
    );
}
