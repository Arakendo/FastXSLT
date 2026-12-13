use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn principal_namespace_alias_rewrites_included_literal_results() {
    const SOURCE: &str = "urn:fastxslt:included-namespace-alias:source";
    const PRINCIPAL: &str = "https://example.invalid/alias/main.xsl";
    const INCLUDED: &str = "https://example.invalid/alias/included.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:axsl="urn:literal-xsl" exclude-result-prefixes="axsl"><xsl:output omit-xml-declaration="yes"/><xsl:include href="included.xsl"/><xsl:namespace-alias stylesheet-prefix="axsl" result-prefix="xsl"/><xsl:template match="/"><axsl:stylesheet version="1.0"><xsl:apply-templates select="doc/*"/></axsl:stylesheet></xsl:template><xsl:template match="b"><axsl:template match="b"/></xsl:template></xsl:stylesheet>"#;
    let included = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:axsl="urn:literal-xsl" exclude-result-prefixes="axsl"><xsl:template match="a"><axsl:template match="a"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 24_576));
    resources
        .admit(SOURCE, b"<doc><a/><b/></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(PRINCIPAL, principal.to_vec())
        .expect("admit principal stylesheet");
    resources
        .admit(INCLUDED, included.to_vec())
        .expect("admit included stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile aliased include graph");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("included-alias", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute aliased include graph");

    assert_eq!(
        results.by_request["included-alias"].serialized,
        "<xsl:stylesheet xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\" version=\"1.0\"><xsl:template match=\"a\"></xsl:template><xsl:template match=\"b\"></xsl:template></xsl:stylesheet>"
    );
}

#[test]
fn principal_namespace_alias_outranks_imported_alias_for_all_literal_results() {
    const SOURCE: &str = "urn:fastxslt:imported-namespace-alias:source";
    const PRINCIPAL: &str = "https://example.invalid/imported-alias/main.xsl";
    const IMPORTED: &str = "https://example.invalid/imported-alias/imported.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:literal="urn:literal" exclude-result-prefixes="literal"><xsl:import href="imported.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:namespace-alias stylesheet-prefix="literal" result-prefix="xsl"/><xsl:template match="/"><literal:bar/><xsl:apply-imports/></xsl:template></xsl:stylesheet>"#;
    let imported = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:literal="urn:literal" xmlns:other="urn:other" exclude-result-prefixes="literal other"><xsl:namespace-alias stylesheet-prefix="literal" result-prefix="other"/><xsl:template match="/"><literal:bar/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 24_576));
    for (identity, bytes) in [
        (SOURCE, b"<doc/>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (IMPORTED, imported.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile aliased import graph");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("imported-alias", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute aliased import graph");
    let serialized = &results.by_request["imported-alias"].serialized;

    assert_eq!(serialized.matches("<xsl:bar").count(), 2);
    assert!(!serialized.contains("urn:other"));
    assert!(!serialized.contains("other:bar"));
}
