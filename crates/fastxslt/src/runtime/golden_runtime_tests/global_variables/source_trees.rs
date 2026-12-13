use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn xslt10_for_each_text_trees_share_local_and_global_source_semantics() {
    const SOURCE: &str = "urn:fastxslt:for-each-text-tree:source";
    const STYLESHEET: &str = "urn:fastxslt:for-each-text-tree:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<docs><a>X</a><a>Y</a><a>Z</a></docs>".to_vec())
        .expect("admit for-each-text-tree source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:param name="global"><xsl:for-each select="/docs/a"><xsl:value-of select="."/></xsl:for-each></xsl:param><xsl:template match="docs"><xsl:variable name="local"><xsl:for-each select="a"><xsl:value-of select="."/></xsl:for-each></xsl:variable><out><xsl:value-of select="$global"/><xsl:text>|</xsl:text><xsl:value-of select="$local"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit for-each-text-tree stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile local and global for-each text-tree constructors");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("for-each-text-tree", "result", SOURCE))
        .expect("admit for-each-text-tree request");

    let results = execute_transform_set(builder.seal())
        .expect("execute local and global for-each text-tree constructors");
    assert_eq!(
        results.by_request["for-each-text-tree"].serialized,
        "<out>XYZ|XYZ</out>"
    );
}

#[test]
fn xslt10_global_copy_of_document_materializes_an_invocation_temporary_tree() {
    const SOURCE: &str = "urn:fastxslt:global-source-copy:source";
    const OTHER_SOURCE: &str = "urn:fastxslt:global-source-copy:other-source";
    const STYLESHEET: &str = "urn:fastxslt:global-source-copy:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="tree"><xsl:copy-of select="/"/></xsl:variable><xsl:template match="/"><out><xsl:copy-of select="$tree"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(
            SOURCE,
            b"<doc id=\"source\">first<child/>second<!--note--><?pi value?></doc>".to_vec(),
        )
        .expect("admit source");
    resources
        .admit(OTHER_SOURCE, b"<other>separate invocation</other>".to_vec())
        .expect("admit other source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile global source copy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 2, policy(8_192));
    builder
        .add(request("global-source-copy", "result", SOURCE))
        .expect("admit request");
    builder
        .add(request(
            "other-global-source-copy",
            "other-result",
            OTHER_SOURCE,
        ))
        .expect("admit other request");

    let results = execute_transform_set(builder.seal()).expect("execute global source copy");

    assert_eq!(
        results.by_request["global-source-copy"].serialized,
        "<out><doc id=\"source\">first<child></child>second<!--note--><?pi value?></doc></out>"
    );
    assert_eq!(
        results.by_request["other-global-source-copy"].serialized,
        "<out><other>separate invocation</other></out>"
    );
}

#[test]
fn xslt10_global_text_parts_compose_source_paths_and_literal_text() {
    const SOURCE: &str = "urn:fastxslt:global-source-text-parts:source";
    const STYLESHEET: &str = "urn:fastxslt:global-source-text-parts:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="first"><xsl:value-of select="//Test/@a"/>x</xsl:variable><xsl:variable name="second"><xsl:value-of select="//Test/@b"/>y</xsl:variable><xsl:template match="/"><out><xsl:copy-of select="$first"/><xsl:text>|</xsl:text><xsl:copy-of select="$second"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(SOURCE, br#"<doc><Test a="A" b="B"/></doc>"#.to_vec())
        .expect("admit source");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile source text parts");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("global-source-text-parts", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute source text parts");

    assert_eq!(
        results.by_request["global-source-text-parts"].serialized,
        "<out>Ax|By</out>"
    );
}

#[test]
fn xslt10_global_constructed_tree_evaluates_nested_source_value_per_invocation() {
    const FIRST_SOURCE: &str = "urn:fastxslt:global-constructed-source:first";
    const SECOND_SOURCE: &str = "urn:fastxslt:global-constructed-source:second";
    const STYLESHEET: &str = "urn:fastxslt:global-constructed-source:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 16_384));
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:variable name="tree"><root><static>kept</static><dynamic><xsl:value-of select="doc/value"/></dynamic></root></xsl:variable><xsl:template match="/"><xsl:copy-of select="$tree"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    resources
        .admit(FIRST_SOURCE, b"<doc><value>first</value></doc>".to_vec())
        .expect("admit first source");
    resources
        .admit(SECOND_SOURCE, b"<doc><value>second</value></doc>".to_vec())
        .expect("admit second source");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile source-valued global tree");
    let mut builder = TransformSetBuilder::new(snapshot, program, 2, policy(8_192));
    builder
        .add(request("first", "first-result", FIRST_SOURCE))
        .expect("admit first request");
    builder
        .add(request("second", "second-result", SECOND_SOURCE))
        .expect("admit second request");

    let results = execute_transform_set(builder.seal()).expect("execute source-valued globals");

    assert_eq!(
        results.by_request["first"].serialized,
        "<root><static>kept</static><dynamic>first</dynamic></root>"
    );
    assert_eq!(
        results.by_request["second"].serialized,
        "<root><static>kept</static><dynamic>second</dynamic></root>"
    );
}
