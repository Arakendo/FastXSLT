use super::super::ExecutionFailure;
use super::{
    CancellationToken, ExecutionPolicy, FailureCategory, HashSet, SOURCE_ID, STYLESHEET_ID,
    TransformSetBuilder, WorkDomain, WorkLimits, compile_resource, execute_transform_set, policy,
    request, snapshot,
};

type ConfigureWorkLimits = fn(&mut WorkLimits);

fn execute_with_work_limits(request_id: &str, work_limits: WorkLimits) -> ExecutionFailure {
    let snapshot = snapshot();
    let program = compile_resource(&snapshot, STYLESHEET_ID).expect("compile once");
    let mut builder = TransformSetBuilder::new(
        snapshot,
        program,
        1,
        ExecutionPolicy {
            denied_sources: HashSet::new(),
            serialized_byte_limit: 4_096,
            work_limits,
        },
    );
    builder
        .add(request(request_id, "controlled-result", SOURCE_ID))
        .expect("admit controlled request");
    execute_transform_set(builder.seal()).expect_err("work limit should stop execution")
}

#[test]
fn explicit_source_denial_is_distinct_from_missing_resource() {
    let snapshot = snapshot();
    let program = compile_resource(&snapshot, STYLESHEET_ID).expect("compile once");
    let mut denied_sources = HashSet::new();
    denied_sources.insert(SOURCE_ID.to_owned());
    let mut builder = TransformSetBuilder::new(
        snapshot,
        program,
        1,
        ExecutionPolicy {
            denied_sources,
            serialized_byte_limit: 4_096,
            work_limits: WorkLimits::unbounded(),
        },
    );

    let failure = builder
        .add(request("denied", "denied-result", SOURCE_ID))
        .expect_err("admitted source should still be deniable");

    assert_eq!(failure.code, "FXRS0003");
    assert_eq!(failure.category, FailureCategory::Denied);
    assert_eq!(failure.request_id.as_deref(), Some("denied"));
}

#[test]
fn serialization_stops_before_exceeding_the_host_byte_limit() {
    let snapshot = snapshot();
    let program = compile_resource(&snapshot, STYLESHEET_ID).expect("compile once");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(16));
    builder
        .add(request("limited", "limited-result", SOURCE_ID))
        .expect("add limited request");

    let failure = execute_transform_set(builder.seal()).expect_err("output should be limited");

    assert_eq!(failure.code, "FXSR0002");
    assert_eq!(failure.category, FailureCategory::Limit);
    assert_eq!(failure.request_id.as_deref(), Some("limited"));
    assert_eq!(failure.work_domain, None);
}

#[test]
fn host_cancellation_is_observed_as_cooperative_control_not_a_budget_failure() {
    let snapshot = snapshot();
    let program = compile_resource(&snapshot, STYLESHEET_ID).expect("compile once");
    let token = CancellationToken::new();
    let mut controlled_request = request("cancelled", "cancelled-result", SOURCE_ID);
    controlled_request.cancellation = token.clone();
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096));
    builder
        .add(controlled_request)
        .expect("admit cancellable request");
    token.cancel();

    let failure = execute_transform_set(builder.seal()).expect_err("cancelled work should stop");

    assert_eq!(failure.code, "FXCT0001");
    assert_eq!(failure.category, FailureCategory::Cancelled);
    assert_eq!(failure.request_id.as_deref(), Some("cancelled"));
    assert_eq!(failure.work_domain, Some(WorkDomain::XmlEvent));
}

#[test]
fn each_implemented_layer_charges_its_own_work_domain() {
    let cases: [(WorkDomain, ConfigureWorkLimits); 8] = [
        (WorkDomain::XmlEvent, |limits: &mut WorkLimits| {
            limits.xml_events = 0;
        }),
        (WorkDomain::XdmNode, |limits: &mut WorkLimits| {
            limits.xdm_nodes = 1;
        }),
        (WorkDomain::XPathNodeVisit, |limits: &mut WorkLimits| {
            limits.xpath_node_visits = 0;
        }),
        (WorkDomain::XdmStringValueNode, |limits: &mut WorkLimits| {
            limits.xdm_string_value_nodes = 0;
        }),
        (WorkDomain::XsltInstruction, |limits: &mut WorkLimits| {
            limits.xslt_instructions = 0;
        }),
        (WorkDomain::ResultNode, |limits: &mut WorkLimits| {
            limits.result_nodes = 0;
        }),
        (WorkDomain::ResultTextByte, |limits: &mut WorkLimits| {
            limits.result_text_bytes = 0;
        }),
        (WorkDomain::SerializedByte, |limits: &mut WorkLimits| {
            limits.serialized_bytes = 0;
        }),
    ];

    for (domain, configure) in cases {
        let mut limits = WorkLimits::unbounded();
        configure(&mut limits);
        let failure = execute_with_work_limits(domain.name(), limits);

        assert_eq!(failure.code, "FXCT0002");
        assert_eq!(failure.category, FailureCategory::Limit);
        assert_eq!(failure.request_id.as_deref(), Some(domain.name()));
        assert_eq!(failure.work_domain, Some(domain));
    }
}

#[test]
fn result_text_reserves_new_destination_only_after_both_charges() {
    use super::super::{InvocationControl, charged_text_destination};
    for (node_limit, byte_limit) in [(0, 4096), (1, 4095), (1, 4096)] {
        let mut nodes = Vec::new();
        let mut limits = WorkLimits::unbounded();
        limits.result_nodes = node_limit;
        limits.result_text_bytes = byte_limit;
        let mut control = InvocationControl::new(CancellationToken::new(), limits);
        let result = charged_text_destination(&mut nodes, 4096, "reserve", &mut control);
        if node_limit == 1 && byte_limit == 4096 {
            let text = result.unwrap();
            assert!(text.is_empty());
            assert!(text.capacity() >= 4096);
            assert_eq!(control.consumed(WorkDomain::ResultTextByte), 4096);
        } else {
            assert_eq!(result.unwrap_err().code, "FXCT0002");
            assert!(nodes.is_empty());
        }
    }
}
