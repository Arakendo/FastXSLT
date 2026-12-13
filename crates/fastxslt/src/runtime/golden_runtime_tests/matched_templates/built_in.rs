use super::{
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn temporary_tree_shallow_skip_traverses_elements_and_drops_unmatched_text() {
    const SOURCE: &str = "urn:fastxslt:temporary-shallow-skip:source";
    const STYLESHEET: &str = "urn:fastxslt:temporary-shallow-skip:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:mode name="temporary" on-no-match="shallow-skip"/>
        <xsl:variable name="temporary"><x>head<keep>middle</keep>tail</x></xsl:variable>
        <xsl:template match="/"><out><xsl:apply-templates select="$temporary" mode="temporary"/></out></xsl:template>
        <xsl:template match="keep" mode="temporary"><kept/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit temporary shallow-skip stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile temporary shallow-skip stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("temporary-shallow-skip", "result", SOURCE))
        .expect("admit temporary shallow-skip request");

    let results =
        execute_transform_set(builder.seal()).expect("execute temporary shallow-skip traversal");
    assert_eq!(
        results.by_request["temporary-shallow-skip"].serialized,
        "<out><kept></kept></out>"
    );
}

#[test]
fn temporary_tree_deep_skip_descends_only_from_the_document_node() {
    const SOURCE: &str = "urn:fastxslt:temporary-deep-skip:source";
    const STYLESHEET: &str = "urn:fastxslt:temporary-deep-skip:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:mode name="temporary" on-no-match="deep-skip"/>
        <xsl:variable name="temporary"><x><keep/><drop><keep/></drop><keep/></x></xsl:variable>
        <xsl:template match="/"><xsl:apply-templates select="$temporary" mode="temporary"/></xsl:template>
        <xsl:template match="x" mode="temporary"><out><xsl:apply-templates mode="temporary"/></out></xsl:template>
        <xsl:template match="keep" mode="temporary"><kept/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<principal/>".to_vec())
        .expect("admit principal source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit temporary deep-skip stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile temporary deep-skip stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("temporary-deep-skip", "result", SOURCE))
        .expect("admit temporary deep-skip request");

    let results =
        execute_transform_set(builder.seal()).expect("execute temporary deep-skip traversal");
    assert_eq!(
        results.by_request["temporary-deep-skip"].serialized,
        "<out><kept></kept><kept></kept></out>"
    );
}

#[test]
fn default_selection_uses_built_in_element_and_text_rules() {
    const BUILT_IN_SOURCE: &str = "urn:fastxslt:golden:built-in-rules:source";
    const BUILT_IN_STYLESHEET: &str = "urn:fastxslt:golden:built-in-rules:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 4_096, 8_192));
    resources
        .admit(
            BUILT_IN_SOURCE,
            include_bytes!("../../../../../../corpus/golden/built-in-template-rules/input.xml")
                .to_vec(),
        )
        .expect("admit built-in-rule source");
    resources
        .admit(
            BUILT_IN_STYLESHEET,
            include_bytes!(
                "../../../../../../corpus/golden/built-in-template-rules/stylesheet.xsl"
            )
            .to_vec(),
        )
        .expect("admit built-in-rule stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, BUILT_IN_STYLESHEET)
        .expect("compile built-in-rule stylesheet once");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request(
            "built-in-request",
            "built-in-result",
            BUILT_IN_SOURCE,
        ))
        .expect("add built-in-rule request");

    let results = execute_transform_set(builder.seal()).expect("execute built-in-rule set");

    assert_eq!(
        results.by_request["built-in-request"].serialized,
        include_str!("../../../../../../corpus/golden/built-in-template-rules/expected.xml").trim()
    );
}

#[test]
fn unmatched_attributes_use_the_built_in_string_value_rule() {
    const SOURCE: &str = "urn:fastxslt:built-in-attribute:source";
    const STYLESHEET: &str = "urn:fastxslt:built-in-attribute:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, br#"<root value="kept"/>"#.to_vec())
        .expect("admit attribute source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="root/@value"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit attribute stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile attribute stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("attribute-request", "attribute-result", SOURCE))
        .expect("add attribute request");

    let results = execute_transform_set(builder.seal()).expect("execute attribute request");
    assert_eq!(
        results.by_request["attribute-request"].serialized,
        "<out>kept</out>"
    );
}

#[test]
fn shallow_copy_preserves_comments_and_attribute_template_results() {
    const SOURCE: &str = "urn:fastxslt:shallow-copy-boundary:source";
    const STYLESHEET: &str = "urn:fastxslt:shallow-copy-boundary:stylesheet";
    let cases: [(&[u8], &[u8], &str); 2] = [
        (
            b"<root><!--retained source comment--></root>",
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:mode on-no-match="shallow-copy"/></xsl:stylesheet>"#,
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><root><!--retained source comment--></root>",
        ),
        (
            br#"<root code="intercepted"/>"#,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:mode on-no-match="shallow-copy"/><xsl:template match="@code"><xsl:value-of select="."/></xsl:template></xsl:stylesheet>"#,
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><root>intercepted</root>",
        ),
    ];

    for (source, stylesheet, expected) in cases {
        let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
        resources
            .admit(SOURCE, source.to_vec())
            .expect("admit shallow-copy boundary source");
        resources
            .admit(STYLESHEET, stylesheet.to_vec())
            .expect("admit shallow-copy boundary stylesheet");
        let snapshot = resources.seal();
        let program =
            compile_resource(&snapshot, STYLESHEET).expect("compile bounded shallow-copy policy");
        let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
        builder
            .add(request("shallow-copy", "result", SOURCE))
            .expect("admit shallow-copy boundary request");

        let results = execute_transform_set(builder.seal())
            .expect("represented shallow-copy result path must execute");
        assert_eq!(results.by_request["shallow-copy"].serialized, expected);
    }
}

#[test]
fn deep_skip_descends_from_document_and_drops_unmatched_element_subtrees() {
    const SOURCE: &str = "urn:fastxslt:deep-skip:source";
    const STYLESHEET: &str = "urn:fastxslt:deep-skip:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(
            SOURCE,
            b"<root><keep/><drop><keep/></drop><keep/></root>".to_vec(),
        )
        .expect("admit deep-skip source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:mode on-no-match="deep-skip"/><xsl:template match="root"><out><xsl:apply-templates/></out></xsl:template><xsl:template match="keep"><kept/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit deep-skip stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile deep-skip policy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("deep-skip", "result", SOURCE))
        .expect("admit deep-skip request");

    let results = execute_transform_set(builder.seal()).expect("execute deep-skip transform");

    assert_eq!(
        results.by_request["deep-skip"].serialized,
        "<out><kept></kept><kept></kept></out>"
    );
}
