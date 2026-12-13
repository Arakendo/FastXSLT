use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_apply_templates_to_literal_document_root_uses_external_source_context() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:apply-templates select="document('extra.xml')" mode="external"/></xsl:template><xsl:template match="/" mode="external"><foo><xsl:value-of select="external/value"/></foo></xsl:template></xsl:stylesheet>"#;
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
            b"<external><value>sealed</value></external>".to_vec(),
        )
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile literal document-root template dispatch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-template", "result", SOURCE))
        .expect("admit document-template request");

    let results = execute_transform_set(builder.seal())
        .expect("execute literal document-root template dispatch");
    assert_eq!(
        results.by_request["document-template"].serialized,
        "<foo>sealed</foo>"
    );
}

#[test]
fn xslt10_apply_templates_to_literal_document_children_uses_external_source_context() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:apply-templates select="document('extra.xml')/*" mode="external"/></xsl:template><xsl:template match="external" mode="external"><foo><xsl:value-of select="value"/></foo></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            EXTRA,
            b"<external><value>sealed</value></external>".to_vec(),
        )
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile literal document-child template dispatch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-child-template", "result", SOURCE))
        .expect("admit document-child request");

    let results = execute_transform_set(builder.seal())
        .expect("execute literal document-child template dispatch");
    assert_eq!(
        results.by_request["document-child-template"].serialized,
        "<foo>sealed</foo>"
    );
}

#[test]
fn xslt10_apply_templates_to_literal_document_descendants_preserves_focus_and_parameters() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTRA: &str = "https://example.test/job/extra.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="document('extra.xml')//body"><xsl:with-param name="arg">ok</xsl:with-param></xsl:apply-templates></out></xsl:template><xsl:template match="body"><xsl:param name="arg">wrong</xsl:param><xsl:value-of select="$arg"/><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            EXTRA,
            b"<external><group><body/></group><body/></external>".to_vec(),
        )
        .expect("admit sealed supplemental document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile literal document-descendant template dispatch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("document-descendant-template", "result", SOURCE))
        .expect("admit document-descendant request");

    let results = execute_transform_set(builder.seal())
        .expect("execute literal document-descendant template dispatch");
    assert_eq!(
        results.by_request["document-descendant-template"].serialized,
        "<out>ok1/2;ok2/2;</out>"
    );
}

#[test]
fn xslt10_apply_templates_to_source_selected_documents_preserves_focus_and_parameters() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const FIRST: &str = "https://example.test/job/first.xml";
    const SECOND: &str = "https://example.test/job/second.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="document(principal/doc)//body"><xsl:with-param name="arg">ok</xsl:with-param></xsl:apply-templates></out></xsl:template><xsl:template match="body"><xsl:param name="arg">wrong</xsl:param><xsl:value-of select="$arg"/><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<principal><doc>first.xml</doc><doc>second.xml</doc></principal>".to_vec(),
        )
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(FIRST, b"<external><body>one</body></external>".to_vec())
        .expect("admit first sealed document");
    resources
        .admit(
            SECOND,
            b"<external><group><body>two</body></group><body>three</body></external>".to_vec(),
        )
        .expect("admit second sealed document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile source-selected document template dispatch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("source-document-template", "result", SOURCE))
        .expect("admit source-document request");

    let results = execute_transform_set(builder.seal())
        .expect("execute source-selected document template dispatch");
    assert_eq!(
        results.by_request["source-document-template"].serialized,
        "<out>ok1/3:one;ok2/3:two;ok3/3:three;</out>"
    );
}

#[test]
fn xslt10_apply_templates_sorts_descendants_across_source_selected_documents() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const FIRST: &str = "https://example.test/job/first.xml";
    const SECOND: &str = "https://example.test/job/second.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:value-of select="count(document(principal/doc)//body)"/>:<xsl:apply-templates select="document(principal/doc)//body"><xsl:sort select="substring-after(.,'-')"/></xsl:apply-templates></out></xsl:template><xsl:template match="body"><xsl:value-of select="position()"/>:<xsl:value-of select="."/>;</xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<principal><doc>first.xml</doc><doc>second.xml</doc></principal>".to_vec(),
        )
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            FIRST,
            b"<external><body>A-Flirt</body><body>A-Skirt</body></external>".to_vec(),
        )
        .expect("admit first sealed document");
    resources
        .admit(
            SECOND,
            b"<external><body>B-Why</body><body>B-Dry</body><body>B-Pie</body></external>".to_vec(),
        )
        .expect("admit second sealed document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile sorted source-selected document dispatch");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("sorted-source-documents", "result", SOURCE))
        .expect("admit sorted source-document request");

    let results = execute_transform_set(builder.seal())
        .expect("execute sorted source-selected document dispatch");
    assert_eq!(
        results.by_request["sorted-source-documents"].serialized,
        "<out>5:1:B-Dry;2:A-Flirt;3:B-Pie;4:A-Skirt;5:B-Why;</out>"
    );
}

#[test]
fn xslt10_apply_templates_navigates_typed_paths_in_source_selected_and_literal_documents() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    const EXTERNAL: &str = "https://example.test/job/compu.xml";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="catalog"><out><xsl:apply-templates select="document(pointer/urlref/@urlstr)/market.participant/business.identity.group/business.name"/><xsl:text>:</xsl:text><xsl:apply-templates select="document('compu.xml')/market.participant/address.set/*"/></out></xsl:template><xsl:template match="business.name"><xsl:value-of select="."/></xsl:template><xsl:template match="street|city"><xsl:value-of select="."/><xsl:text>;</xsl:text></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 16_384, 32_768));
    resources
        .admit(
            SOURCE,
            b"<catalog><pointer><urlref urlstr=\"compu.xml\"/></pointer></catalog>".to_vec(),
        )
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    resources
        .admit(
            EXTERNAL,
            b"<market.participant><business.identity.group><business.name>CompUSA</business.name></business.identity.group><address.set><street>Main</street><city>Dallas</city></address.set></market.participant>".to_vec(),
        )
        .expect("admit sealed external document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile typed source-selected and literal document paths");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(32_768));
    builder
        .add(request("typed-document-paths", "result", SOURCE))
        .expect("admit typed document-path request");

    let results = execute_transform_set(builder.seal()).expect("execute typed document paths");
    assert_eq!(
        results.by_request["typed-document-paths"].serialized,
        "<out>CompUSA:Main;Dallas;</out>"
    );
}

#[test]
fn xslt10_apply_templates_filters_stylesheet_document_nodes_with_a_local_string_variable() {
    const SOURCE: &str = "https://example.test/job/source.xml";
    const STYLESHEET: &str = "https://example.test/job/style.xsl";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:variable name="chosen" select="'this'"/><out><xsl:apply-templates select="document('')/*/xsl:template[@name=$chosen]" mode="chosen"/></out></xsl:template><xsl:template name="this" match="xsl:template[@name='this']" mode="chosen">selected:<xsl:value-of select="name(.)"/></xsl:template><xsl:template name="that" match="xsl:template[@name='that']" mode="chosen">wrong</xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet document");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile stylesheet-document variable filter");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("stylesheet-variable-filter", "result", SOURCE))
        .expect("admit stylesheet-variable-filter request");

    let results =
        execute_transform_set(builder.seal()).expect("execute stylesheet-document variable filter");
    assert_eq!(
        results.by_request["stylesheet-variable-filter"].serialized,
        "<out>selected:xsl:template</out>"
    );
}
