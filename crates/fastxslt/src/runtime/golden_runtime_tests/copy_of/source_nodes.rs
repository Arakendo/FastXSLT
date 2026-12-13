use super::{
    BTreeMap, CancellationToken, InvocationEntry, ResourceLimits, ResourceSetBuilder,
    TransformRequest, TransformSetBuilder, compile_resource, execute_transform_set, policy,
    request,
};

#[test]
fn initial_template_copy_of_current_copies_a_document_nodes_children() {
    const SOURCE: &str = "urn:fastxslt:initial-template-document-copy:source";
    const STYLESHEET: &str = "urn:fastxslt:initial-template-document-copy:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><a/></doc>".to_vec())
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template name="start"><out><xsl:copy-of select="."/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(TransformRequest {
            identity: "document-copy".to_owned(),
            result_identity: "document-copy-result".to_owned(),
            entry: InvocationEntry::InitialTemplateWithSource {
                resource: SOURCE.to_owned(),
                name: "start".to_owned(),
            },
            parameters: BTreeMap::new(),
            cancellation: CancellationToken::new(),
            cancellation_fault: None,
        })
        .expect("admit initial-template request");

    let results = execute_transform_set(builder.seal()).expect("execute document copy");

    assert_eq!(
        results.by_request["document-copy"].serialized,
        "<out><doc><a></a></doc></out>"
    );
}

#[test]
fn standalone_current_function_reuses_copy_of_current_semantics() {
    const SOURCE: &str = "urn:fastxslt:current-function-copy:source";
    const STYLESHEET: &str = "urn:fastxslt:current-function-copy:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><a/></doc>".to_vec())
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy-of select="current()"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("current-function-copy", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute current-node copy");

    assert_eq!(
        results.by_request["current-function-copy"].serialized,
        "<out><doc><a></a></doc></out>"
    );
}

#[test]
fn copy_of_local_name_predicate_preserves_selected_subtrees_in_document_order() {
    const SOURCE: &str = "urn:fastxslt:copy-local-name:source";
    const STYLESHEET: &str = "urn:fastxslt:copy-local-name:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            br#"<doc xmlns:p="urn:selected"><bar>one</bar><p:bar>two</p:bar><other>no</other></doc>"#
                .to_vec(),
        )
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc"/></out></xsl:template><xsl:template match="doc"><xsl:copy-of select="*[local-name()='bar']"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("copy-local-name", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute local-name copy");

    assert_eq!(
        results.by_request["copy-local-name"].serialized,
        r#"<out><bar xmlns:p="urn:selected">one</bar><p:bar xmlns:p="urn:selected">two</p:bar></out>"#
    );
}

#[test]
fn copy_of_location_path_copies_each_selected_subtree_in_document_order() {
    const SOURCE: &str = "urn:fastxslt:path-copy:source";
    const STYLESHEET: &str = "urn:fastxslt:path-copy:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc><selected id=\"1\"><value>A</value></selected><skip/><selected id=\"2\"><value>B</value></selected></doc>".to_vec(),
        )
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy-of select="/doc/selected"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("path-copy", "path-copy-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute location-path copy");

    assert_eq!(
        results.by_request["path-copy"].serialized,
        "<out><selected id=\"1\"><value>A</value></selected><selected id=\"2\"><value>B</value></selected></out>"
    );
}

#[test]
fn copy_of_location_paths_preserve_attribute_comment_and_processing_instruction_kinds() {
    const SOURCE: &str = "urn:fastxslt:node-kind-copy:source";
    const STYLESHEET: &str = "urn:fastxslt:node-kind-copy:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(
            SOURCE,
            b"<doc id=\"kept\"><!--note--><?work ready?></doc>".to_vec(),
        )
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy-of select="/doc/@id"/><xsl:copy-of select="/doc/comment()"/><xsl:copy-of select="/doc/processing-instruction()"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16_384));
    builder
        .add(request("node-kind-copy", "node-kind-copy-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute node-kind copy");

    assert_eq!(
        results.by_request["node-kind-copy"].serialized,
        "<out id=\"kept\"><!--note--><?work ready?></out>"
    );
}

#[test]
fn copy_of_ancestor_or_self_elements_preserves_reverse_axis_order() {
    const SOURCE: &str = "urn:fastxslt:ancestor-copy:source";
    const STYLESHEET: &str = "urn:fastxslt:ancestor-copy:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<root><mid><leaf/></mid></root>".to_vec())
        .expect("admit source document");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="root/mid/leaf"/></out></xsl:template><xsl:template match="leaf"><xsl:copy-of select="ancestor-or-self::*"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("ancestor-copy", "ancestor-copy-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute ancestor copy");

    assert_eq!(
        results.by_request["ancestor-copy"].serialized,
        "<out><leaf></leaf><mid><leaf></leaf></mid><root><mid><leaf></leaf></mid></root></out>"
    );
}
