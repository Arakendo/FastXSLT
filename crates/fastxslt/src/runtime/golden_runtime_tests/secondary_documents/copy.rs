use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_copy_of_literal_document_uses_only_the_sealed_snapshot() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy-of select="document('extra.xml')"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<source/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(EXTRA, b"<extra><value>sealed</value></extra>".to_vec())
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile literal sealed-snapshot document copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-copy", "result", SOURCE))
        .expect("admit document-copy request");

    let results = execute_transform_set(builder.seal())
        .expect("execute literal sealed-snapshot document copy");
    assert_eq!(
        results.by_request["document-copy"].serialized,
        "<out><extra><value>sealed</value></extra></out>"
    );
}

#[test]
fn xslt10_local_literal_document_variable_retains_invocation_owned_prepared_document() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:variable name="external" select="document('extra.xml')"/><out><xsl:copy-of select="$external"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<source/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(EXTRA, b"<extra><value>sealed</value></extra>".to_vec())
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile local literal-document variable copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("local-document-variable", "result", SOURCE))
        .expect("admit local-document-variable request");

    let results = execute_transform_set(builder.seal())
        .expect("execute local literal-document variable copy");
    assert_eq!(
        results.by_request["local-document-variable"].serialized,
        "<out><extra><value>sealed</value></extra></out>"
    );
}

#[test]
fn xslt10_copy_of_literal_document_descendants_preserves_order_and_no_namespace_test() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy-of select="document('extra.xml')//b"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<source/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            EXTRA,
            br#"<doc><b>one</b><a/><b>two</b><n:b xmlns:n="urn:n">namespaced</n:b></doc>"#.to_vec(),
        )
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile literal sealed-snapshot descendant copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-descendants", "result", SOURCE))
        .expect("admit document-descendants request");

    let results = execute_transform_set(builder.seal())
        .expect("execute literal sealed-snapshot descendant copy");
    assert_eq!(
        results.by_request["document-descendants"].serialized,
        "<out><b>one</b><b>two</b></out>"
    );
}

#[test]
fn xslt10_copy_of_source_document_references_deduplicates_and_uses_sealed_resources() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const FIRST: &str = "https://example.test/job/first.xml";
    const SECOND: &str = "https://example.test/job/second.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy-of select="document(refs/ref)//item"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<refs><ref>first.xml</ref><ref>second.xml</ref><ref>first.xml</ref></refs>".to_vec(),
        )
        .expect("admit source-derived document references");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(FIRST, b"<doc><item>one</item></doc>".to_vec())
        .expect("admit first sealed document");
    resources
        .admit(SECOND, b"<doc><item>two</item></doc>".to_vec())
        .expect("admit second sealed document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile source-derived sealed-snapshot document copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("source-document-copy", "result", SOURCE))
        .expect("admit source-document-copy request");

    let results = execute_transform_set(builder.seal())
        .expect("execute source-derived sealed-snapshot document copy");
    assert_eq!(
        results.by_request["source-document-copy"].serialized,
        "<out><item>one</item><item>two</item></out>"
    );
}

#[test]
fn xslt10_copy_of_qualified_stylesheet_document_descendants_uses_expanded_names() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:my="urn:my" exclude-result-prefixes="my"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy-of select="document('')//my:data"/></out></xsl:template><my:data>selected</my:data></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile qualified stylesheet-document copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("qualified-document-copy", "result", SOURCE))
        .expect("admit qualified-document-copy request");

    let results =
        execute_transform_set(builder.seal()).expect("execute qualified stylesheet-document copy");
    assert_eq!(
        results.by_request["qualified-document-copy"].serialized,
        "<out><my:data xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\" xmlns:my=\"urn:my\">selected</my:data></out>"
    );
}

#[test]
fn xslt10_copy_of_qualified_stylesheet_document_path_applies_predicate() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:ped="urn:ped" exclude-result-prefixes="ped"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy-of select="document('')/xsl:stylesheet/ped:test[@attrib='selected']"/></out></xsl:template><ped:test attrib="selected">yes</ped:test><ped:test attrib="other">no</ped:test></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile qualified stylesheet-document path copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("qualified-document-path", "result", SOURCE))
        .expect("admit qualified-document-path request");

    let results = execute_transform_set(builder.seal())
        .expect("execute qualified stylesheet-document path copy");
    assert_eq!(
        results.by_request["qualified-document-path"].serialized,
        "<out><ped:test xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\" xmlns:ped=\"urn:ped\" attrib=\"selected\">yes</ped:test></out>"
    );
}
