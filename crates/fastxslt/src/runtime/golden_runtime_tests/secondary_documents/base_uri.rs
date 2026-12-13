use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_global_literal_document_variable_uses_declaring_module_base_and_sealed_snapshot() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const MODULE: &str = "https://example.test/job/modules/globals.xsl";
    const EXTRA: &str = "https://example.test/job/modules/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:include href="modules/globals.xsl"/><xsl:template match="/"><out><xsl:call-template name="emit"/></out></xsl:template></xsl:stylesheet>"#;
    let module = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:variable name="external" select="document('extra.xml')"/><xsl:template name="emit"><xsl:value-of select="$external/doc/value"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(SOURCE, b"<source/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit principal stylesheet");
    resources
        .admit(MODULE, module.to_vec())
        .expect("admit included module");
    resources
        .admit(EXTRA, b"<doc><value>module-relative</value></doc>".to_vec())
        .expect("admit sealed module-relative document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile included global literal-document variable");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("global-document-variable", "result", SOURCE))
        .expect("admit global-document-variable request");

    let results = execute_transform_set(builder.seal())
        .expect("execute included global literal-document variable");
    assert_eq!(
        results.by_request["global-document-variable"].serialized,
        "<out>module-relative</out>"
    );
}

#[test]
fn xslt10_copy_of_literal_document_uses_source_node_set_base_identity() {
    const SOURCE: &str = "https://example.test/job/source/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/source/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="root"><out><xsl:copy-of select="document('extra.xml',section)"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 16_384, 32_768));
    resources
        .admit(SOURCE, b"<root><section/></root>".to_vec())
        .expect("admit source base document");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(EXTRA, b"<external>sealed</external>".to_vec())
        .expect("admit base-relative sealed document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile two-argument sealed-snapshot document copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("two-argument-document-copy", "result", SOURCE))
        .expect("admit two-argument document request");

    let results = execute_transform_set(builder.seal())
        .expect("execute two-argument sealed-snapshot document copy");
    assert_eq!(
        results.by_request["two-argument-document-copy"].serialized,
        "<out><external>sealed</external></out>"
    );
}

#[test]
fn xslt10_copy_of_literal_document_uses_literal_document_base_identity() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const BASE: &str = "https://example.test/job/level1/base.xml";
    const TARGET: &str = "https://example.test/job/level1/level2/target.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy-of select="document('level2/target.xml',document('level1/base.xml'))"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(SOURCE, b"<source/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(BASE, b"<base/>".to_vec())
        .expect("admit literal base document");
    resources
        .admit(TARGET, b"<target>sealed</target>".to_vec())
        .expect("admit target document relative to literal base");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile literal-document base reference");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("literal-base-document-copy", "result", SOURCE))
        .expect("admit literal-base document request");

    let results = execute_transform_set(builder.seal())
        .expect("execute literal-base sealed-snapshot document copy");
    assert_eq!(
        results.by_request["literal-base-document-copy"].serialized,
        "<out><target>sealed</target></out>"
    );
}

#[test]
fn xslt10_copy_of_variable_document_uses_source_root_base_identity() {
    const SOURCE: &str = "https://example.test/job/source/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const TARGET: &str = "https://example.test/job/source/target.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:variable name="target" select="'target.xml'"/><xsl:template match="/"><out><xsl:copy-of select="document($target,/)"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 16_384, 32_768));
    resources
        .admit(SOURCE, b"<source/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(TARGET, b"<target>sealed</target>".to_vec())
        .expect("admit target relative to source root");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile variable document reference with source-root base");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("variable-document-copy", "result", SOURCE))
        .expect("admit variable-document request");

    let results = execute_transform_set(builder.seal())
        .expect("execute variable sealed-snapshot document copy");
    assert_eq!(
        results.by_request["variable-document-copy"].serialized,
        "<out><target>sealed</target></out>"
    );
}

#[test]
fn xslt10_nested_source_documents_preserve_reference_node_base_identity() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const FIRST: &str = "https://example.test/job/first.xml";
    const SECOND: &str = "https://example.test/job/second.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="root"><out><xsl:copy-of select="document(document(places))"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(SOURCE, b"<root><places>first.xml</places></root>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(FIRST, b"<jump>second.xml</jump>".to_vec())
        .expect("admit first referenced document");
    resources
        .admit(SECOND, b"<target>nested</target>".to_vec())
        .expect("admit nested target document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile nested source-derived document references");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("nested-source-document", "result", SOURCE))
        .expect("admit nested source-document request");

    let results = execute_transform_set(builder.seal())
        .expect("execute nested source-derived document references");
    assert_eq!(
        results.by_request["nested-source-document"].serialized,
        "<out><target>nested</target></out>"
    );
}

#[test]
fn xslt10_nested_literal_document_path_preserves_reference_node_base_identity() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const FIRST: &str = "https://example.test/job/level1/first.xml";
    const SECOND: &str = "https://example.test/job/level1/level2/second.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="root"><out><xsl:copy-of select="document(document('level1/first.xml')/*/filename)/*/body"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(SOURCE, b"<root/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            FIRST,
            b"<doc><filename>level2/second.xml</filename></doc>".to_vec(),
        )
        .expect("admit first literal document");
    resources
        .admit(SECOND, b"<doc><body>nested</body></doc>".to_vec())
        .expect("admit nested target document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile nested literal-document reference path");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("nested-literal-document", "result", SOURCE))
        .expect("admit nested literal-document request");

    let results = execute_transform_set(builder.seal())
        .expect("execute nested literal-document reference path");
    assert_eq!(
        results.by_request["nested-literal-document"].serialized,
        "<out><body>nested</body></out>"
    );
}

#[test]
fn xslt10_copy_of_source_document_references_use_explicit_literal_base() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const BASE: &str = "https://example.test/job/level1/base.xml";
    const TARGET: &str = "https://example.test/job/level1/level2/target.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="root"><out><xsl:copy-of select="document(filename,document('level1/base.xml'))/target/value"/></out></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<root><filename>level2/target.xml</filename></root>".to_vec(),
        )
        .expect("admit source-derived reference");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(BASE, b"<base/>".to_vec())
        .expect("admit explicit literal base document");
    resources
        .admit(TARGET, b"<target><value>sealed</value></target>".to_vec())
        .expect("admit source-referenced target document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile source document reference with explicit base");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("source-explicit-base-copy", "result", SOURCE))
        .expect("admit source-explicit-base request");

    let results = execute_transform_set(builder.seal())
        .expect("execute source document reference with explicit base");
    assert_eq!(
        results.by_request["source-explicit-base-copy"].serialized,
        "<out><value>sealed</value></out>"
    );
}

#[test]
fn xslt10_apply_templates_selects_document_children_with_an_explicit_source_base() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="root"><out><xsl:apply-templates select="document(ref,base)/*"><xsl:with-param name="arg" select="'ok'"/></xsl:apply-templates></out></xsl:template><xsl:template match="external"><xsl:param name="arg"/><xsl:value-of select="$arg"/>:<xsl:value-of select="value"/>;</xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<root><base/><ref>first.xml</ref><ref>second.xml</ref></root>".to_vec(),
        )
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            "https://example.test/job/first.xml",
            b"<external><value>one</value></external>".to_vec(),
        )
        .expect("admit first sealed document");
    resources
        .admit(
            "https://example.test/job/second.xml",
            b"<external><value>two</value></external>".to_vec(),
        )
        .expect("admit second sealed document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile explicit-base source-document child dispatch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("source-document-children", "result", SOURCE))
        .expect("admit source-document child request");

    let results = execute_transform_set(builder.seal())
        .expect("execute explicit-base source-document child dispatch");
    assert_eq!(
        results.by_request["source-document-children"].serialized,
        "<out>ok:one;ok:two;</out>"
    );
}
