use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn temporary_tree_builtins_preserve_mixed_text_in_document_order() {
    const TEMP_SOURCE: &str = "urn:fastxslt:temporary-text:source";
    const TEMP_STYLESHEET: &str = "urn:fastxslt:temporary-text:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="2.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="temporary"><x>head<y>middle</y>tail</x></xsl:variable>
        <xsl:template match="/"><out><xsl:apply-templates select="$temporary" mode="temporary"/></out></xsl:template>
        <xsl:template match="/" mode="temporary"><tree><xsl:apply-templates mode="temporary"/></tree></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(TEMP_SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(TEMP_STYLESHEET, stylesheet.to_vec())
        .expect("admit mixed temporary-tree stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, TEMP_STYLESHEET)
        .expect("compile mixed temporary-tree stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("temporary-text", "result", TEMP_SOURCE))
        .expect("admit temporary-text request");

    let results = execute_transform_set(builder.seal()).expect("execute temporary text traversal");
    assert_eq!(
        results.by_request["temporary-text"].serialized,
        "<out><tree>headmiddletail</tree></out>"
    );
}

#[test]
fn temporary_path_templates_receive_the_selected_sequence_focus() {
    const SOURCE: &str = "urn:fastxslt:temporary-focus:source";
    const STYLESHEET: &str = "urn:fastxslt:temporary-focus:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="temporary"><items><item/><item/></items></xsl:variable>
        <xsl:template match="/"><out><xsl:apply-templates select="$temporary/items/item" mode="temporary"/></out></xsl:template>
        <xsl:template match="item" mode="temporary"><seen p="{position()}" n="{last()}"/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit temporary-focus stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile temporary focus AVTs");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("temporary-focus", "result", SOURCE))
        .expect("admit temporary-focus request");

    let results = execute_transform_set(builder.seal()).expect("execute temporary focus");

    assert_eq!(
        results.by_request["temporary-focus"].serialized,
        "<out><seen p=\"1\" n=\"2\"></seen><seen p=\"2\" n=\"2\"></seen></out>"
    );
}

#[test]
fn qualified_temporary_path_dispatches_a_matching_union_alternative() {
    const PATH_SOURCE: &str = "urn:fastxslt:temporary-path:source";
    const PATH_STYLESHEET: &str = "urn:fastxslt:temporary-path:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="2.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
        xmlns:db="http://docbook.org/docbook-ng"
        xmlns:m="http://docbook.org/xslt/ns/mode"
        exclude-result-prefixes="db m">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:variable name="dummy"><db:book><db:info><db:title>Book Title</db:title></db:info><db:chapter><db:info><db:title>ChapterTitle</db:title></db:info></db:chapter></db:book></xsl:variable>
        <xsl:template match="/"><xsl:apply-templates select="$dummy/db:book/db:chapter/db:info/db:title" mode="m:titlepage-mode"/></xsl:template>
        <xsl:template match="db:chapter/db:info/db:title | db:appendix/db:info/db:title | db:preface/db:info/db:title | db:bibliography/db:info/db:title" mode="m:titlepage-mode" priority="100"><high><xsl:apply-templates/></high></xsl:template>
        <xsl:template match="db:title" mode="m:titlepage-mode"><low/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(PATH_SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(PATH_STYLESHEET, stylesheet.to_vec())
        .expect("admit qualified temporary-path stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PATH_STYLESHEET)
        .expect("compile qualified temporary-path stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("temporary-path", "result", PATH_SOURCE))
        .expect("admit temporary-path request");

    let results = execute_transform_set(builder.seal()).expect("execute qualified temporary path");
    assert_eq!(
        results.by_request["temporary-path"].serialized,
        "<high>ChapterTitle</high>"
    );
}
