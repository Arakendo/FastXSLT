use super::{
    AtomicValue, FailureCategory, InvocationParameter, ResourceLimits, ResourceSetBuilder,
    ResultNode, SOURCE_ID, STYLESHEET_ID, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request, snapshot,
};

#[test]
fn golden_transform_executes_through_an_unordered_identified_set() {
    let snapshot = snapshot();
    let program = compile_resource(&snapshot, STYLESHEET_ID).expect("compile once");
    let mut builder = TransformSetBuilder::new(snapshot, program, 4, policy(4_096));
    builder
        .add(request("request-a", "result-a.html", SOURCE_ID))
        .expect("add first request");
    builder
        .add(request("request-b", "result-b.html", SOURCE_ID))
        .expect("add second request");

    let results = execute_transform_set(builder.seal()).expect("execute set");

    assert_eq!(results.completion_order, ["request-b", "request-a"]);
    let first = &results.by_request["request-a"];
    assert_eq!(first.result_id, "result-a.html");
    assert_eq!(
        first.semantic.children,
        [ResultNode::Element {
            name: crate::xml::quick_xml_experiment::ExpandedName {
                namespace: None,
                local: "message".to_owned(),
            },
            namespaces: Vec::new().into(),
            attributes: Vec::new(),
            children: vec![ResultNode::Text("Hello, FastXSLT!".to_owned())],
        }]
    );
    assert_eq!(first.serialized, "<message>Hello, FastXSLT!</message>");
    assert_eq!(
        format!("{}\n", first.serialized),
        include_str!("../../../../../../corpus/golden/hello/expected.xml")
    );
    assert_eq!(results.by_request["request-b"].semantic, first.semantic);
}

#[test]
fn batch_of_one_matches_the_same_semantic_and_serialization_path() {
    let snapshot = snapshot();
    let program = compile_resource(&snapshot, STYLESHEET_ID).expect("compile once");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(request("only", "only-result", SOURCE_ID))
        .expect("add request");

    let results = execute_transform_set(builder.seal()).expect("execute one");

    assert_eq!(results.completion_order, ["only"]);
    assert_eq!(
        results.by_request["only"].serialized,
        "<message>Hello, FastXSLT!</message>"
    );
}

#[test]
fn invocation_parameters_override_global_defaults_without_cross_request_state() {
    const PARAMETER_STYLESHEET: &str = "urn:fastxslt:invocation-parameter:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE_ID, br"<doc/>".to_vec())
        .expect("admit invocation-parameter source");
    resources
        .admit(
            PARAMETER_STYLESHEET,
            br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="3.0"><xsl:param name="message">default</xsl:param><xsl:template match="/"><out><xsl:value-of select="$message"/></out></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit invocation-parameter stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PARAMETER_STYLESHEET)
        .expect("compile invocation-parameter stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 2, policy(4_096));

    builder
        .add(request("default", "default-result", SOURCE_ID))
        .expect("admit defaulted request");
    let mut overridden = request("overridden", "overridden-result", SOURCE_ID);
    overridden.parameters.insert(
        "message".to_owned(),
        InvocationParameter {
            value: AtomicValue::string("host supplied").into(),
            tunnel: false,
        },
    );
    builder
        .add(overridden)
        .expect("admit parameterized request");

    let results = execute_transform_set(builder.seal()).expect("execute parameterized set");
    assert_eq!(
        results.by_request["default"].serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><out>default</out>"
    );
    assert_eq!(
        results.by_request["overridden"].serialized,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><out>host supplied</out>"
    );
}

#[test]
fn builder_rejects_duplicates_limits_and_unadmitted_sibling_results() {
    let snapshot = snapshot();
    let program = compile_resource(&snapshot, STYLESHEET_ID).expect("compile once");
    let mut builder = TransformSetBuilder::new(snapshot, program, 2, policy(4_096));
    builder
        .add(request("first", "future.xml", SOURCE_ID))
        .expect("add first request");

    let failure = builder
        .add(request("first", "other.xml", SOURCE_ID))
        .expect_err("duplicate request should fail");
    assert_eq!(failure.code, "FXBT0002");
    assert_eq!(failure.category, FailureCategory::Invalid);

    let failure = builder
        .add(request("second", "future.xml", SOURCE_ID))
        .expect_err("duplicate result should fail");
    assert_eq!(failure.code, "FXBT0003");

    let failure = builder
        .add(request("second", "second-result", "future.xml"))
        .expect_err("a sibling result is not an admitted source");
    assert_eq!(failure.code, "FXRS0001");
    assert_eq!(failure.category, FailureCategory::MissingResource);

    builder
        .add(request("second", "second-result", SOURCE_ID))
        .expect("failed additions do not mutate the builder");
    let failure = builder
        .add(request("third", "third-result", SOURCE_ID))
        .expect_err("request limit should fail");
    assert_eq!(failure.code, "FXBT0001");
    assert_eq!(failure.category, FailureCategory::Limit);
}
