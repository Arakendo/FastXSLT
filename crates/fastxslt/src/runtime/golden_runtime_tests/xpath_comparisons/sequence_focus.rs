use super::{
    FailureCategory, ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn value_of_position_and_last_use_the_current_sequence_focus() {
    const SOURCE: &str = "urn:fastxslt:value-focus:source";
    const STYLESHEET: &str = "urn:fastxslt:value-focus:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><item/><item/><item/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/item"/></out></xsl:template><xsl:template match="item"><at><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/></at></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile focus operations");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("value-focus", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute focus operations");
    assert_eq!(
        results.by_request["value-focus"].serialized,
        "<out><at>1/3</at><at>2/3</at><at>3/3</at></out>"
    );
}

#[test]
fn value_of_focus_equality_uses_apply_and_for_each_focus() {
    const SOURCE: &str = "urn:fastxslt:value-focus-equality:source";
    const STYLESHEET: &str = "urn:fastxslt:value-focus-equality:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><item/><item/><item/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/item"/><xsl:for-each select="doc/item"><size><xsl:value-of select="3 = last()"/></size></xsl:for-each></out></xsl:template><xsl:template match="item"><at><xsl:value-of select="position() = 2"/>/<xsl:value-of select="last() = 3"/></at></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile focus equalities");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("value-focus-equality", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute focus equalities");
    assert_eq!(
        results.by_request["value-focus-equality"].serialized,
        "<out><at>false/true</at><at>true/true</at><at>false/true</at><size>true</size><size>true</size><size>true</size></out>"
    );
}

#[test]
fn focus_boolean_comparisons_use_the_current_sequence_focus() {
    const SOURCE: &str = "urn:fastxslt:boolean-focus:source";
    const STYLESHEET: &str = "urn:fastxslt:boolean-focus:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<doc><item>A</item><item>B</item><item>C</item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:if test="position()=1">[</xsl:if><xsl:value-of select="."/><xsl:if test="position()!=last()">,</xsl:if><xsl:if test="position()=last()">]</xsl:if></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile focus comparison");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("boolean-focus", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute focus comparison");
    assert_eq!(
        results.by_request["boolean-focus"].serialized,
        "<out>[A,B,C]</out>"
    );
}

#[test]
fn focus_relations_compose_with_short_circuit_and() {
    const SOURCE: &str = "urn:fastxslt:boolean-focus-range:source";
    const STYLESHEET: &str = "urn:fastxslt:boolean-focus-range:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<doc><item>A</item><item>B</item><item>C</item><item>D</item><item>E</item><item>F</item><item>G</item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:if test="position() &gt;= 2 and position() &lt;= 6"><xsl:value-of select="."/></xsl:if></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile focus range");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("boolean-focus-range", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute focus range");
    assert_eq!(
        results.by_request["boolean-focus-range"].serialized,
        "<out>BCDEF</out>"
    );
}

#[test]
fn focus_equality_supports_the_ceiling_of_half_the_sequence_size() {
    const SOURCE: &str = "urn:fastxslt:boolean-focus-middle:source";
    const STYLESHEET: &str = "urn:fastxslt:boolean-focus-middle:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<doc><item>A</item><item>B</item><item>C</item><item>D</item><item>E</item><item>F</item><item>G</item></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:if test="position() = ceiling(last() div 2)"><xsl:value-of select="."/></xsl:if></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile focus middle");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("boolean-focus-middle", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute focus middle");
    assert_eq!(
        results.by_request["boolean-focus-middle"].serialized,
        "<out>D</out>"
    );
}

#[test]
fn context_position_modulo_predicates_use_the_dynamic_focus() {
    const SOURCE: &str = "urn:fastxslt:position-modulo:source";
    const STYLESHEET: &str = "urn:fastxslt:position-modulo:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br"<doc><n/><n/><n/><n/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="doc/n"><xsl:if test="position() mod 2 = 0">even</xsl:if><xsl:if test="1 = position() mod 2">odd</xsl:if>|</xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile position modulo tests");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("position-modulo", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute position modulo tests");
    assert_eq!(
        results.by_request["position-modulo"].serialized,
        "odd|even|odd|even|"
    );
}

#[test]
fn xslt10_position_modulo_variable_uses_numeric_effective_boolean_value() {
    const SOURCE: &str = "urn:fastxslt:xslt10-position-modulo-variable:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-position-modulo-variable:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br"<doc><n/><n/><n/><n/><n/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:call-template name="emit"><xsl:with-param name="divisor" select="3"/></xsl:call-template></xsl:template><xsl:template name="emit"><xsl:param name="divisor"/><xsl:for-each select="doc/n"><xsl:if test="position() mod $divisor"><xsl:value-of select="position()"/></xsl:if></xsl:for-each></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 position modulo variable predicate");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("position-modulo", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute modulo predicate");
    assert_eq!(results.by_request["position-modulo"].serialized, "1245");
}

#[test]
fn modern_position_modulo_variable_boolean_remains_unsupported() {
    const STYLESHEET: &str = "urn:fastxslt:modern-position-modulo-variable:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 4_096, 8_192));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:param name="divisor" select="3"/><xsl:template match="/"><xsl:if test="position() mod $divisor"><out/></xsl:if></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();

    let failure = compile_resource(&snapshot, STYLESHEET)
        .expect_err("modern variable modulo composition remains unsupported");

    assert_eq!(failure.code, "FXXP1002");
    assert_eq!(failure.category, FailureCategory::Unsupported);
}
