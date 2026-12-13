use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn principal_template_after_two_includes_wins_same_precedence_conflict() {
    const SOURCE: &str = "urn:fastxslt:include-order:source";
    const PRINCIPAL: &str = "https://example.invalid/include-order/main.xsl";
    const MODULES: [(&str, &[u8]); 4] = [
        (
            "https://example.invalid/include-order/b.xsl",
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="d.xsl"/><xsl:template match="unused-b">B</xsl:template></xsl:stylesheet>"#,
        ),
        (
            "https://example.invalid/include-order/c.xsl",
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="e.xsl"/><xsl:template match="title">C</xsl:template></xsl:stylesheet>"#,
        ),
        (
            "https://example.invalid/include-order/d.xsl",
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="unused-d">D</xsl:template></xsl:stylesheet>"#,
        ),
        (
            "https://example.invalid/include-order/e.xsl",
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="title">E</xsl:template></xsl:stylesheet>"#,
        ),
    ];
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/title"/></out></xsl:template><xsl:include href="b.xsl"/><xsl:include href="c.xsl"/><xsl:template match="title">MAIN</xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(6, 8_192, 32_768));
    resources
        .admit(SOURCE, b"<doc><title>value</title></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(PRINCIPAL, principal.to_vec())
        .expect("admit principal stylesheet");
    for (identity, bytes) in MODULES {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit stylesheet dependency");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile include graph");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("include-order", "include-order-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute include-order case");

    assert_eq!(
        results.by_request["include-order"].serialized,
        "<out>MAIN</out>"
    );
}

#[test]
fn same_precedence_include_keeps_higher_binding_over_an_inherited_import() {
    const SOURCE: &str = "urn:fastxslt:included-import-binding:source";
    const PRINCIPAL: &str = "https://example.invalid/included-import-binding/main.xsl";
    const INCLUDED: &str = "https://example.invalid/included-import-binding/included.xsl";
    const IMPORTED: &str = "https://example.invalid/included-import-binding/imported.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:include href="included.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:variable name="value" select="'principal'"/><xsl:template match="/"><out><xsl:value-of select="$value"/></out></xsl:template></xsl:stylesheet>"#;
    let included = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="imported.xsl"/></xsl:stylesheet>"#;
    let imported = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:variable name="value" select="'imported'"/></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 8_192, 24_576));
    for (identity, bytes) in [
        (SOURCE, b"<doc/>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (INCLUDED, included.as_slice()),
        (IMPORTED, imported.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile included import binding");
    assert_eq!(program.global_bindings.len(), 1);
    assert_eq!(program.global_bindings[0].import_precedence, 0);
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "included-import-binding",
            "included-import-binding-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute included import binding");

    assert_eq!(
        results.by_request["included-import-binding"].serialized,
        "<out>principal</out>"
    );
}

#[test]
fn included_root_template_competes_in_textual_declaration_order() {
    const SOURCE: &str = "urn:fastxslt:included-root-order:source";
    const PRINCIPAL: &str = "https://example.invalid/included-root-order/main.xsl";
    const INCLUDED: &str = "https://example.invalid/included-root-order/included.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><principal/></xsl:template><xsl:include href="included.xsl"/></xsl:stylesheet>"#;
    let included = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><included/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 4_096, 12_288));
    for (identity, bytes) in [
        (SOURCE, b"<doc/>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (INCLUDED, included.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile duplicate root rules");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "included-root-order",
            "included-root-order-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute duplicate root rules");

    assert_eq!(
        results.by_request["included-root-order"].serialized,
        "<included></included>"
    );
}

#[test]
fn included_import_outranks_an_earlier_principal_import() {
    const SOURCE: &str = "urn:fastxslt:included-import-precedence:source";
    const PRINCIPAL: &str = "https://example.invalid/included-import-precedence/main.xsl";
    const EARLIER: &str = "https://example.invalid/included-import-precedence/earlier.xsl";
    const INCLUDED: &str = "https://example.invalid/included-import-precedence/included.xsl";
    const LATER: &str = "https://example.invalid/included-import-precedence/later.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="earlier.xsl"/><xsl:include href="included.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/item"/></out></xsl:template></xsl:stylesheet>"#;
    let earlier = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="item"><earlier/></xsl:template></xsl:stylesheet>"#;
    let included = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="later.xsl"/></xsl:stylesheet>"#;
    let later = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="item"><later/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(5, 8_192, 40_960));
    resources
        .admit(SOURCE, b"<doc><item/></doc>".to_vec())
        .expect("admit source");
    for (identity, bytes) in [
        (PRINCIPAL, principal.as_slice()),
        (EARLIER, earlier.as_slice()),
        (INCLUDED, included.as_slice()),
        (LATER, later.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit stylesheet module");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile mixed module graph");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "included-import-precedence",
            "included-import-precedence-result",
            SOURCE,
        ))
        .expect("admit request");

    let results =
        execute_transform_set(builder.seal()).expect("execute mixed-precedence transform");

    assert_eq!(
        results.by_request["included-import-precedence"].serialized,
        "<out><later></later></out>"
    );
}
