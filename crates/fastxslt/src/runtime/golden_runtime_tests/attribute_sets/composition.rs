use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_local_attribute_set_inheritance_applies_references_before_local_values() {
    const SOURCE: &str = "urn:fastxslt:inherited-attribute-set:source";
    const STYLESHEET: &str = "urn:fastxslt:inherited-attribute-set:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="base"><xsl:attribute name="color">green</xsl:attribute><xsl:attribute name="size">14pt</xsl:attribute></xsl:attribute-set><xsl:attribute-set name="middle" use-attribute-sets="base"><xsl:attribute name="color">blue</xsl:attribute><xsl:attribute name="decoration">underline</xsl:attribute></xsl:attribute-set><xsl:attribute-set name="outer" use-attribute-sets="middle"><xsl:attribute name="color">black</xsl:attribute></xsl:attribute-set><xsl:template match="/"><out xsl:use-attribute-sets="outer"><xsl:attribute name="decoration">none</xsl:attribute></out></xsl:template></xsl:stylesheet>"#;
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
        .add(request("inherited-attribute-set", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["inherited-attribute-set"].serialized,
        "<out size=\"14pt\" color=\"black\" decoration=\"none\"></out>"
    );
}

#[test]
fn xslt10_same_name_attribute_set_declarations_compose_in_document_order() {
    const SOURCE: &str = "urn:fastxslt:composed-attribute-set:source";
    const STYLESHEET: &str = "urn:fastxslt:composed-attribute-set:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="left"><xsl:attribute name="left">yes</xsl:attribute></xsl:attribute-set><xsl:attribute-set name="right"><xsl:attribute name="right">from-set</xsl:attribute></xsl:attribute-set><xsl:attribute-set name="combined" use-attribute-sets="left"><xsl:attribute name="shared">first</xsl:attribute></xsl:attribute-set><xsl:attribute-set name="combined" use-attribute-sets="right"><xsl:attribute name="shared">second</xsl:attribute></xsl:attribute-set><xsl:template match="/"><out xsl:use-attribute-sets="combined"><xsl:attribute name="right">explicit</xsl:attribute></out></xsl:template></xsl:stylesheet>"#;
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
        .add(request("composed-attribute-set", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["composed-attribute-set"].serialized,
        "<out left=\"yes\" shared=\"second\" right=\"explicit\"></out>"
    );
}

#[test]
fn xslt10_attribute_sets_link_across_imported_sibling_and_principal_modules() {
    const SOURCE: &str = "https://fastxslt.test/attribute-set-package/source.xml";
    const PRINCIPAL: &str = "https://fastxslt.test/attribute-set-package/principal.xsl";
    const COLORS: &str = "https://fastxslt.test/attribute-set-package/colors.xsl";
    const TEMPLATE: &str = "https://fastxslt.test/attribute-set-package/template.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="colors.xsl"/><xsl:import href="template.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:attribute-set name="decoration"><xsl:attribute name="decoration">underline</xsl:attribute></xsl:attribute-set><xsl:template match="/"><out><xsl:apply-templates select="doc/item"/></out></xsl:template></xsl:stylesheet>"#;
    let colors = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:attribute-set name="colors"><xsl:attribute name="color">green</xsl:attribute></xsl:attribute-set></xsl:stylesheet>"#;
    let template = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:attribute-set name="font"><xsl:attribute name="font-size">14pt</xsl:attribute></xsl:attribute-set><xsl:template match="item"><xsl:element name="copy" use-attribute-sets="colors decoration font"><xsl:value-of select="."/></xsl:element></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(SOURCE, b"<doc><item>value</item></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(PRINCIPAL, principal.to_vec())
        .expect("admit principal stylesheet");
    resources
        .admit(COLORS, colors.to_vec())
        .expect("admit imported colors stylesheet");
    resources
        .admit(TEMPLATE, template.to_vec())
        .expect("admit imported template stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile attribute-set package");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("cross-module-attribute-sets", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet package");

    assert_eq!(
        results.by_request["cross-module-attribute-sets"].serialized,
        "<out><copy color=\"green\" decoration=\"underline\" font-size=\"14pt\">value</copy></out>"
    );
}

#[test]
fn xslt10_import_precedence_composes_same_name_attribute_sets() {
    const SOURCE: &str = "https://fastxslt.test/attribute-set-precedence/source.xml";
    const PRINCIPAL: &str = "https://fastxslt.test/attribute-set-precedence/principal.xsl";
    const LOWER: &str = "https://fastxslt.test/attribute-set-precedence/lower.xsl";
    const HIGHER: &str = "https://fastxslt.test/attribute-set-precedence/higher.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="lower.xsl"/><xsl:import href="higher.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out xsl:use-attribute-sets="common"/></xsl:template></xsl:stylesheet>"#;
    let lower = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:attribute-set name="common"><xsl:attribute name="shared">lower</xsl:attribute><xsl:attribute name="lower">retained</xsl:attribute></xsl:attribute-set></xsl:stylesheet>"#;
    let higher = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:attribute-set name="common"><xsl:attribute name="shared">higher</xsl:attribute><xsl:attribute name="higher">retained</xsl:attribute></xsl:attribute-set></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    for (identity, bytes) in [
        (SOURCE, b"<doc/>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (LOWER, lower.as_slice()),
        (HIGHER, higher.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit package resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile precedence package");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("attribute-set-precedence", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute precedence package");

    assert_eq!(
        results.by_request["attribute-set-precedence"].serialized,
        "<out lower=\"retained\" shared=\"higher\" higher=\"retained\"></out>"
    );
}
