use super::{
    BTreeMap, CancellationToken, ExpandedName, FailureCategory, InvocationEntry, ResourceLimits,
    ResourceSetBuilder, SOURCE_ID, STYLESHEET_ID, TransformRequest, TransformSetBuilder,
    compile_resource, execute_transform_set, policy, snapshot,
};

#[test]
fn initial_mode_uses_a_source_and_rejects_unknown_compiled_identity() {
    const MODE_STYLESHEET: &str = "urn:fastxslt:initial-mode:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE_ID, br"<doc/>".to_vec())
        .expect("admit initial-mode source");
    resources
        .admit(
            MODE_STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="3.0"><xsl:template match="/" mode="audit"><out>mode</out></xsl:template><xsl:template match="doc" mode="audit"><out>element</out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit initial-mode stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, MODE_STYLESHEET).expect("compile initial mode");
    let mut missing = TransformSetBuilder::new(snapshot.clone(), program.clone(), 1, policy(4_096));
    missing
        .add(TransformRequest {
            identity: "missing-element".to_owned(),
            result_identity: "missing-element-result".to_owned(),
            entry: InvocationEntry::InitialModeElement {
                resource: SOURCE_ID.to_owned(),
                name: "audit".to_owned(),
                element: ExpandedName {
                    namespace: None,
                    local: "missing".to_owned(),
                },
            },
            parameters: BTreeMap::new(),
            cancellation: CancellationToken::new(),
            cancellation_fault: None,
        })
        .expect("known mode and admitted source should pass admission");
    let failure = execute_transform_set(missing.seal())
        .expect_err("missing initial context element should fail execution");
    assert_eq!(failure.code, "FXRT0005");
    assert_eq!(failure.category, FailureCategory::Invalid);
    assert_eq!(failure.request_id.as_deref(), Some("missing-element"));

    let mut builder = TransformSetBuilder::new(snapshot, program, 2, policy(4_096));

    let failure = builder
        .add(TransformRequest {
            identity: "unknown-mode".to_owned(),
            result_identity: "unknown-mode-result".to_owned(),
            entry: InvocationEntry::InitialMode {
                resource: SOURCE_ID.to_owned(),
                name: "missing".to_owned(),
            },
            parameters: BTreeMap::new(),
            cancellation: CancellationToken::new(),
            cancellation_fault: None,
        })
        .expect_err("unknown initial mode should fail request admission");
    assert_eq!(failure.code, "XTDE0045");
    assert_eq!(failure.category, FailureCategory::Invalid);

    builder
        .add(TransformRequest {
            identity: "known-mode".to_owned(),
            result_identity: "known-mode-result".to_owned(),
            entry: InvocationEntry::InitialMode {
                resource: SOURCE_ID.to_owned(),
                name: "audit".to_owned(),
            },
            parameters: BTreeMap::new(),
            cancellation: CancellationToken::new(),
            cancellation_fault: None,
        })
        .expect("failed admission must not poison the builder");
    builder
        .add(TransformRequest {
            identity: "element-mode".to_owned(),
            result_identity: "element-mode-result".to_owned(),
            entry: InvocationEntry::InitialModeElement {
                resource: SOURCE_ID.to_owned(),
                name: "audit".to_owned(),
                element: ExpandedName {
                    namespace: None,
                    local: "doc".to_owned(),
                },
            },
            parameters: BTreeMap::new(),
            cancellation: CancellationToken::new(),
            cancellation_fault: None,
        })
        .expect("admit element initial context");
    let results = execute_transform_set(builder.seal()).expect("execute initial mode");
    assert_eq!(
        results.by_request["known-mode"].serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><out>mode</out>"
    );
    assert_eq!(
        results.by_request["element-mode"].serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><out>element</out>"
    );
}

#[test]
fn initial_template_entry_rejects_an_unknown_compiled_name_without_a_source() {
    let snapshot = snapshot();
    let program = compile_resource(&snapshot, STYLESHEET_ID).expect("compile once");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));

    let failure = builder
        .add(TransformRequest {
            identity: "unknown-entry".to_owned(),
            result_identity: "unknown-result".to_owned(),
            entry: InvocationEntry::InitialTemplate {
                name: "missing".to_owned(),
            },
            parameters: BTreeMap::new(),
            cancellation: CancellationToken::new(),
            cancellation_fault: None,
        })
        .expect_err("unknown initial-template entry should fail admission");

    assert_eq!(failure.code, "XTDE0040");
    assert_eq!(failure.category, FailureCategory::Invalid);
    assert_eq!(failure.request_id.as_deref(), Some("unknown-entry"));
}

#[test]
fn initial_template_position_requires_a_dynamic_focus() {
    const SOURCE: &str = "urn:fastxslt:focusless-initial-template:source";
    const STYLESHEET: &str = "urn:fastxslt:focusless-initial-template:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<unused/>".to_vec())
        .expect("admit unused source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template name="start"><xsl:value-of select="position()"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile focus operation");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(TransformRequest {
            identity: "focusless".to_owned(),
            result_identity: "result".to_owned(),
            entry: InvocationEntry::InitialTemplate {
                name: "start".to_owned(),
            },
            parameters: BTreeMap::new(),
            cancellation: CancellationToken::new(),
            cancellation_fault: None,
        })
        .expect("admit focusless initial template");

    let failure = execute_transform_set(builder.seal())
        .expect_err("position without a dynamic focus must fail");
    assert_eq!(failure.code, "XPDY0002");
    assert_eq!(failure.category, FailureCategory::Invalid);
    assert!(failure.location.is_some());
}

#[test]
fn initial_template_position_comparison_requires_a_dynamic_focus() {
    const SOURCE: &str = "urn:fastxslt:focusless-comparison:source";
    const STYLESHEET: &str = "urn:fastxslt:focusless-comparison:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<unused/>".to_vec())
        .expect("admit unused source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template name="start"><xsl:value-of select="position() = 1"/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile focus comparison");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(TransformRequest {
            identity: "focusless-comparison".to_owned(),
            result_identity: "result".to_owned(),
            entry: InvocationEntry::InitialTemplate {
                name: "start".to_owned(),
            },
            parameters: BTreeMap::new(),
            cancellation: CancellationToken::new(),
            cancellation_fault: None,
        })
        .expect("admit focusless initial template");

    let failure = execute_transform_set(builder.seal())
        .expect_err("position comparison without a dynamic focus must fail");
    assert_eq!(failure.code, "XPDY0002");
    assert_eq!(failure.category, FailureCategory::Invalid);
    assert!(failure.location.is_some());
}
