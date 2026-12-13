use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn included_output_declarations_merge_at_principal_precedence() {
    const SOURCE: &str = "urn:fastxslt:included-output:source";
    const PRINCIPAL: &str = "https://example.invalid/included-output/main.xsl";
    const INCLUDED: &str = "https://example.invalid/included-output/included.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:include href="included.xsl"/><xsl:template match="/"><out>value</out></xsl:template></xsl:stylesheet>"#;
    let included = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" indent="no" omit-xml-declaration="yes"/></xsl:stylesheet>"#;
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
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile included output");
    assert_eq!(program.output.method.as_deref(), Some("xml"));
    assert_eq!(program.output.indent, Some(false));
    assert!(program.output.omit_xml_declaration);
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("included-output", "included-output-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute included output");

    assert_eq!(
        results.by_request["included-output"].serialized,
        "<out>value</out>"
    );
}

#[test]
fn principal_output_shadows_output_imported_through_an_include() {
    const SOURCE: &str = "urn:fastxslt:included-imported-output:source";
    const PRINCIPAL: &str = "https://example.invalid/included-imported-output/main.xsl";
    const INCLUDED: &str = "https://example.invalid/included-imported-output/included.xsl";
    const IMPORTED: &str = "https://example.invalid/included-imported-output/imported.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output indent="no" omit-xml-declaration="yes"/><xsl:include href="included.xsl"/><xsl:template match="/"><out><a/><b/></out></xsl:template></xsl:stylesheet>"#;
    let included = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="imported.xsl"/></xsl:stylesheet>"#;
    let imported = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output indent="yes" omit-xml-declaration="no"/></xsl:stylesheet>"#;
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
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile output precedence graph");
    assert_eq!(program.output.indent, Some(false));
    assert!(program.output.omit_xml_declaration);
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "included-imported-output",
            "included-imported-output-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute output precedence graph");

    assert_eq!(
        results.by_request["included-imported-output"].serialized,
        "<out><a></a><b></b></out>"
    );
}

#[test]
fn imported_omit_xml_declaration_is_inherited_when_unshadowed() {
    const SOURCE: &str = "urn:fastxslt:imported-output-property:source";
    const PRINCIPAL: &str = "https://example.invalid/imported-output-property/main.xsl";
    const IMPORTED: &str = "https://example.invalid/imported-output-property/imported.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="imported.xsl"/><xsl:template match="/"><out>inherited</out></xsl:template></xsl:stylesheet>"#;
    let imported = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 4_096, 12_288));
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
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile imported output property");
    assert_eq!(program.output.method.as_deref(), Some("xml"));
    assert!(program.output.omit_xml_declaration);
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "imported-output-property",
            "imported-output-property-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute imported output property");

    assert_eq!(
        results.by_request["imported-output-property"].serialized,
        "<out>inherited</out>"
    );
}

#[test]
fn included_output_shadows_an_earlier_principal_import() {
    const SOURCE: &str = "urn:fastxslt:included-output-shadow:source";
    const PRINCIPAL: &str = "https://example.invalid/included-output-shadow/main.xsl";
    const IMPORTED: &str = "https://example.invalid/included-output-shadow/imported.xsl";
    const INCLUDED: &str = "https://example.invalid/included-output-shadow/included.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="imported.xsl"/><xsl:include href="included.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><a/><b/></out></xsl:template></xsl:stylesheet>"#;
    let imported = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output indent="yes"/></xsl:stylesheet>"#;
    let included = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output indent="no"/></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 8_192, 24_576));
    for (identity, bytes) in [
        (SOURCE, b"<doc/>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (IMPORTED, imported.as_slice()),
        (INCLUDED, included.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile output precedence graph");
    assert_eq!(program.output.indent, Some(false));
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "included-output-shadow",
            "included-output-shadow-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute output precedence graph");

    assert_eq!(
        results.by_request["included-output-shadow"].serialized,
        "<out><a></a><b></b></out>"
    );
}
