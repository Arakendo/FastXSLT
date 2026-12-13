use super::{
    FailureCategory, ResourceLimits, ResourceSetBuilder, StylesheetCompileLimits,
    TransformSetBuilder, XML_LIMITS, compile_resource, compile_resource_with_denied_and_limits,
    execute_transform_set, policy, request,
};

#[test]
fn linear_include_then_import_chain_reuses_module_composition() {
    const SOURCE: &str = "urn:fastxslt:linear-module-chain:source";
    const PRINCIPAL: &str = "https://example.invalid/linear-module-chain/main.xsl";
    const INCLUDED: &str = "https://example.invalid/linear-module-chain/included.xsl";
    const IMPORTED: &str = "https://example.invalid/linear-module-chain/imported.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:include href="included.xsl"/><xsl:template match="/"><out><xsl:apply-templates select="doc/title"/></out></xsl:template></xsl:stylesheet>"#;
    let included = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="imported.xsl"/><xsl:template match="unused">INCLUDED</xsl:template></xsl:stylesheet>"#;
    let imported = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="title">IMPORTED</xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 8_192, 32_768));
    resources
        .admit(SOURCE, b"<doc><title>value</title></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(PRINCIPAL, principal.to_vec())
        .expect("admit principal stylesheet");
    resources
        .admit(INCLUDED, included.to_vec())
        .expect("admit included stylesheet");
    resources
        .admit(IMPORTED, imported.to_vec())
        .expect("admit imported stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile linear module chain");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "linear-module-chain",
            "linear-module-chain-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute linear module chain");

    assert_eq!(
        results.by_request["linear-module-chain"].serialized,
        "<out>IMPORTED</out>"
    );
}

#[test]
fn nested_include_branch_reuses_two_program_composition() {
    const SOURCE: &str = "urn:fastxslt:nested-include-branch:source";
    const PRINCIPAL: &str = "https://example.invalid/nested-include-branch/main.xsl";
    const MIDDLE: &str = "https://example.invalid/nested-include-branch/middle.xsl";
    const LEFT: &str = "https://example.invalid/nested-include-branch/left.xsl";
    const RIGHT: &str = "https://example.invalid/nested-include-branch/right.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:include href="middle.xsl"/><xsl:template match="/"><xsl:call-template name="left"/><xsl:call-template name="right"/></xsl:template></xsl:stylesheet>"#;
    let middle = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:include href="left.xsl"/><xsl:include href="right.xsl"/></xsl:stylesheet>"#;
    let left = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template name="left">LEFT</xsl:template></xsl:stylesheet>"#;
    let right = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template name="right">RIGHT</xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(5, 8_192, 40_960));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    for (identity, bytes) in [
        (PRINCIPAL, principal.as_slice()),
        (MIDDLE, middle.as_slice()),
        (LEFT, left.as_slice()),
        (RIGHT, right.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit stylesheet module");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile nested include branch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "nested-include-branch",
            "nested-include-branch-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute nested include branch");

    assert_eq!(
        results.by_request["nested-include-branch"].serialized,
        "LEFTRIGHT"
    );
}

#[test]
fn nested_import_branch_composes_more_than_two_programs_without_crossing_siblings() {
    const SOURCE: &str = "urn:fastxslt:nested-import-branch:source";
    const PRINCIPAL: &str = "https://example.invalid/nested-import-branch/main.xsl";
    const MIDDLE: &str = "https://example.invalid/nested-import-branch/middle.xsl";
    const LEAF: &str = "https://example.invalid/nested-import-branch/leaf.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes" cdata-section-elements="main-data"/><xsl:include href="middle.xsl"/><xsl:template match="/"><out><main-data>main</main-data><xsl:call-template name="winner"/><xsl:apply-templates select="doc/item"/></out></xsl:template><xsl:template name="winner"><winner>principal</winner></xsl:template></xsl:stylesheet>"#;
    let middle = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="leaf.xsl"/><xsl:import href="leaf.xsl"/><xsl:import href="leaf.xsl"/><xsl:import href="leaf.xsl"/><xsl:template match="item"><middle><xsl:apply-imports/></middle></xsl:template></xsl:stylesheet>"#;
    let leaf = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output cdata-section-elements="leaf-data"/><xsl:template name="winner"><winner>imported</winner></xsl:template><xsl:template match="item"><leaf><leaf-data><xsl:value-of select="."/></leaf-data><xsl:apply-imports/></leaf></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 8_192, 32_768));
    for (identity, bytes) in [
        (SOURCE, b"<doc><item>value</item></doc>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (MIDDLE, middle.as_slice()),
        (LEAF, leaf.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource_with_denied_and_limits(
        &snapshot,
        PRINCIPAL,
        std::iter::empty(),
        StylesheetCompileLimits::new(2, 6, 49_152, 8, XML_LIMITS),
    )
    .expect("compile nested repeated-import branch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "nested-import-branch",
            "nested-import-branch-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute nested import branch");

    assert_eq!(
        results.by_request["nested-import-branch"].serialized,
        "<out><main-data><![CDATA[main]]></main-data><winner>principal</winner><middle><leaf><leaf-data><![CDATA[value]]></leaf-data>value</leaf></middle></out>"
    );
}

#[test]
fn include_before_import_is_rejected_before_module_composition() {
    const PRINCIPAL: &str = "https://example.invalid/import-order/main.xsl";
    const INCLUDED: &str = "https://example.invalid/import-order/included.xsl";
    const IMPORTED: &str = "https://example.invalid/import-order/imported.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:include href="included.xsl"/><xsl:import href="imported.xsl"/></xsl:stylesheet>"#;
    let dependency =
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"/>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 24_576));
    resources
        .admit(PRINCIPAL, principal.to_vec())
        .expect("admit principal stylesheet");
    resources
        .admit(INCLUDED, dependency.to_vec())
        .expect("admit included stylesheet");
    resources
        .admit(IMPORTED, dependency.to_vec())
        .expect("admit imported stylesheet");
    let snapshot = resources.seal();

    let failure = compile_resource(&snapshot, PRINCIPAL)
        .expect_err("an import after an include must be a static error");

    assert_eq!(failure.code, "XTSE0200");
    assert_eq!(failure.category, FailureCategory::Invalid);
}
