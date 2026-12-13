use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_value_of_literal_document_path_uses_the_sealed_snapshot() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:strip-space elements="*"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:value-of select="document('extra.xml')/external/value"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<principal><value>wrong</value></principal>".to_vec(),
        )
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            EXTRA,
            b"<external>  <value>sealed</value>  </external>".to_vec(),
        )
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile literal sealed-snapshot document value path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-value", "result", SOURCE))
        .expect("admit document-value request");

    let results = execute_transform_set(builder.seal())
        .expect("execute literal sealed-snapshot document value path");
    assert_eq!(
        results.by_request["document-value"].serialized,
        "<out>sealed</out>"
    );
}

#[test]
fn xslt10_stylesheet_document_filter_scalarizes_a_principal_source_variable() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="document-element"><xsl:variable name="chosen" select="chooser"/><out><xsl:apply-templates select="document('')/*/xsl:template[@name=$chosen]"/></out></xsl:template><xsl:template name="this" match="xsl:template[@name='this']">wrong</xsl:template><xsl:template name="that" match="xsl:template[@name='that']">selected:<xsl:apply-templates select="document('source.xml')//inside" mode="external"/></xsl:template><xsl:template match="inside" mode="external"><xsl:value-of select="@flag"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<document-element><chooser>that</chooser><inside flag=\"okay\"/></document-element>"
                .to_vec(),
        )
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile principal-source stylesheet-document filter");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("source-variable-filter", "result", SOURCE))
        .expect("admit source-variable-filter request");

    let results = execute_transform_set(builder.seal())
        .expect("execute principal-source stylesheet-document filter");
    assert_eq!(
        results.by_request["source-variable-filter"].serialized,
        "<out>selected:okay</out>"
    );
}

#[test]
fn xslt10_literal_document_root_detaches_principal_node_string_values() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:variable name="principal" select="principal/value"/><xsl:for-each select="document('extra.xml')"><xsl:value-of select="$principal"/></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<principal><value>principal</value></principal>".to_vec(),
        )
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            EXTRA,
            b"<external><value>external</value></external>".to_vec(),
        )
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile guarded literal document-root for-each");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-variable", "result", SOURCE))
        .expect("admit document-variable request");

    let results = execute_transform_set(builder.seal())
        .expect("principal node identity is detached before switching documents");
    assert_eq!(
        results.by_request["document-variable"].serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>principal"
    );
}

#[test]
fn xslt10_literal_document_root_preserves_detached_node_set_scalar_semantics() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:key name="codes" match="item" use="@code"/><xsl:template match="/"><xsl:variable name="queries" select="principal/query"/><xsl:for-each select="document('extra.xml')"><out><xsl:value-of select="count($queries)"/><xsl:if test="$queries"><xsl:text>:</xsl:text></xsl:if><xsl:apply-templates select="key('codes', $queries)"/></out></xsl:for-each></xsl:template><xsl:template match="item"><xsl:value-of select="@name"/><xsl:text>;</xsl:text></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<principal><query>x</query><query>y</query></principal>".to_vec(),
        )
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            EXTRA,
            b"<external><item code=\"x\" name=\"one\"/><item code=\"y\" name=\"two\"/></external>"
                .to_vec(),
        )
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile detached node-set scalar semantics");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-node-set", "result", SOURCE))
        .expect("admit document-node-set request");

    let results =
        execute_transform_set(builder.seal()).expect("execute detached node-set scalar semantics");
    assert_eq!(
        results.by_request["document-node-set"].serialized,
        "<out>2:one;two;</out>"
    );
}
