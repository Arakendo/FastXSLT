use super::{
    FailureCategory, ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn source_attribute_copy_uses_the_existing_pending_attribute_owner() {
    const SOURCE: &str = "urn:fastxslt:source-attribute-copy:source";
    const STYLESHEET: &str = "urn:fastxslt:source-attribute-copy:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br#"<doc a="A" b="B"/>"#.to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/@b | doc/@a"/></out></xsl:template><xsl:template match="@*"><xsl:copy/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile source attribute copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("source-attribute-copy", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute source attribute copy");
    assert_eq!(
        results.by_request["source-attribute-copy"].serialized,
        "<out a=\"A\" b=\"B\"></out>"
    );
}

#[test]
fn source_element_copy_absorbs_attributes_produced_by_its_body() {
    const SOURCE: &str = "urn:fastxslt:identity-copy:source";
    const STYLESHEET: &str = "urn:fastxslt:identity-copy:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc b="B" a="A"><child>value</child></doc>"#.to_vec(),
        )
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:apply-templates/></xsl:template><xsl:template match="@*|node()"><xsl:copy><xsl:apply-templates select="@*|node()"/></xsl:copy></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile identity copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("identity-copy", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute identity copy");
    assert_eq!(
        results.by_request["identity-copy"].serialized,
        "<doc b=\"B\" a=\"A\"><child>value</child></doc>"
    );
}

#[test]
fn xslt10_unattached_attributes_are_ignored_but_attached_calls_remain_attributes() {
    const SOURCE: &str = "urn:fastxslt:xslt10-unattached-attribute:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-unattached-attribute:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, br#"<doc late="ignored"/>"#.to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:attribute name="orphan">ignored</xsl:attribute><out><xsl:call-template name="attribute"/><child/><xsl:copy-of select="doc/@late"/></out></xsl:template><xsl:template name="attribute"><xsl:attribute name="kept">yes</xsl:attribute></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile recovery stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-unattached-attribute", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute recovery stylesheet");
    assert_eq!(
        results.by_request["xslt10-unattached-attribute"].serialized,
        "<out kept=\"yes\"><child></child></out>"
    );
}

#[test]
fn modern_unattached_attributes_remain_dynamic_errors() {
    const SOURCE: &str = "urn:fastxslt:modern-unattached-attribute:source";
    const STYLESHEET: &str = "urn:fastxslt:modern-unattached-attribute:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:attribute name="orphan">invalid</xsl:attribute></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile modern stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("modern-unattached-attribute", "result", SOURCE))
        .expect("admit request");

    let failure =
        execute_transform_set(builder.seal()).expect_err("modern unattached attribute must fail");
    assert_eq!(failure.code, "XTDE0410");
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn xslt10_source_copy_ignores_static_attributes_after_child_content() {
    const SOURCE: &str = "urn:fastxslt:xslt10-late-copy-attribute:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-late-copy-attribute:stylesheet";
    const MODERN: &str = "urn:fastxslt:modern-late-copy-attribute:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="doc"><xsl:copy><child/><xsl:attribute name="late">ignored</xsl:attribute></xsl:copy></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            MODERN,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="doc"><xsl:copy><child/><xsl:attribute name="late">invalid</xsl:attribute></xsl:copy></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit modern stylesheet");
    let snapshot = resources.seal();
    let failure = compile_resource(&snapshot, MODERN).expect_err("modern late attribute must fail");
    assert_eq!(failure.code, "XTDE0410");
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile late-attribute recovery");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("xslt10-late-copy-attribute", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute late-attribute recovery");
    assert_eq!(
        results.by_request["xslt10-late-copy-attribute"].serialized,
        "<doc><child></child></doc>"
    );
}

#[test]
fn source_copy_attribute_ordering_distinguishes_attribute_only_copy_of() {
    const SOURCE: &str = "urn:fastxslt:copy-attribute-order:source";
    const STYLESHEET: &str = "urn:fastxslt:copy-attribute-order:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br#"<doc source="copied"/>"#.to_vec())
        .expect("admit source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="doc"><xsl:copy><xsl:copy-of select="@source"/><xsl:attribute name="computed">kept</xsl:attribute></xsl:copy></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile attribute ordering");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("copy-attribute-order", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute attribute ordering");
    assert_eq!(
        results.by_request["copy-attribute-order"].serialized,
        "<doc computed=\"kept\" source=\"copied\"></doc>"
    );
}

#[test]
fn xslt10_duplicate_result_attributes_recover_with_the_last_value() {
    const SOURCE: &str = "urn:fastxslt:duplicate-attribute-recovery:source";
    const STYLESHEET: &str = "urn:fastxslt:duplicate-attribute-recovery:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out literal="wrong"><xsl:attribute name="literal">right</xsl:attribute><xsl:attribute name="computed">wrong</xsl:attribute><xsl:attribute name="computed">right</xsl:attribute><child/><xsl:attribute name="late">ignored</xsl:attribute></out></xsl:template></xsl:stylesheet>"#;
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
        .add(request("duplicate-attribute-recovery", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["duplicate-attribute-recovery"].serialized,
        "<out literal=\"right\" computed=\"right\"><child></child></out>"
    );
}

#[test]
fn source_copy_computed_attribute_reads_the_current_source_attribute() {
    const SOURCE: &str = "urn:fastxslt:source-copy-attribute:source";
    const STYLESHEET: &str = "urn:fastxslt:source-copy-attribute:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:copy><xsl:attribute name="copied"><xsl:value-of select="@source"/></xsl:attribute></xsl:copy></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><item source=\"first\"/><item/></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile source-copy attribute");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "source-copy-attribute",
            "source-copy-attribute-result",
            SOURCE,
        ))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute source-copy attribute request");

    assert_eq!(
        results.by_request["source-copy-attribute"].serialized,
        "<out><item copied=\"first\"></item><item copied=\"\"></item></out>"
    );
}

#[test]
fn source_copy_reuses_computed_namespaced_number_attributes() {
    const SOURCE: &str = "urn:fastxslt:source-copy-namespaced-number:source";
    const STYLESHEET: &str = "urn:fastxslt:source-copy-namespaced-number:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><a/><b/></doc>".to_vec())
        .expect("admit namespaced-number source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:copy-attribute"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/*"/></out></xsl:template><xsl:template match="*"><xsl:copy><xsl:attribute name="p:id"><xsl:number level="any" count="*"/></xsl:attribute></xsl:copy></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit namespaced-number stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile source-copy namespaced number attribute");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("source-copy-namespaced-number", "result", SOURCE))
        .expect("admit namespaced-number request");

    let results = execute_transform_set(builder.seal())
        .expect("execute source-copy namespaced number attribute");
    assert_eq!(
        results.by_request["source-copy-namespaced-number"].serialized,
        r#"<out xmlns:p="urn:copy-attribute"><a xmlns:ns0="urn:copy-attribute" p:id="2"></a><b xmlns:ns0="urn:copy-attribute" p:id="3"></b></out>"#
    );
}

#[test]
fn xslt10_source_copy_attribute_uses_first_selected_node_string_value() {
    const SOURCE: &str = "urn:fastxslt:source-copy-path-attribute:source";
    const STYLESHEET: &str = "urn:fastxslt:source-copy-path-attribute:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="doc/item"><xsl:copy><xsl:copy-of select="@level"/><xsl:attribute name="data"><xsl:value-of select="text()"/></xsl:attribute></xsl:copy></xsl:for-each></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc><item level=\"1\">first<child/>second</item></doc>".to_vec(),
        )
        .expect("admit source");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile source-copy path attribute");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "source-copy-path-attribute",
            "source-copy-path-attribute-result",
            SOURCE,
        ))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute source-copy path attribute request");

    assert_eq!(
        results.by_request["source-copy-path-attribute"].serialized,
        "<out><item data=\"first\" level=\"1\"></item></out>"
    );
}
