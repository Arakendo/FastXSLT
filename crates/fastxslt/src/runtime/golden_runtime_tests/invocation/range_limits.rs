use super::{
    CancellationToken, ExecutionPolicy, FailureCategory, HashSet, InvocationControl,
    ResourceLimits, ResourceSetBuilder, TransformSetBuilder, WorkDomain, WorkLimits,
    compile_resource, execute_transform_set, materialize_integer_range, request,
};

#[test]
fn integer_range_materialization_charges_each_atomic_item_before_retention() {
    let mut limits = WorkLimits::unbounded();
    limits.xpath_operations = 9;
    let mut control = InvocationControl::new(CancellationToken::new(), limits);

    let failure = materialize_integer_range(1, 10, "range-request", &mut control)
        .expect_err("the tenth item must exceed the nine-operation budget");

    assert_eq!(failure.category, FailureCategory::Limit);
    assert_eq!(failure.work_domain, Some(WorkDomain::XPathOperation));
    assert_eq!(failure.request_id.as_deref(), Some("range-request"));
}

#[test]
fn atomic_apply_range_observes_control_before_span_proportional_retention() {
    const SOURCE: &str = "urn:fastxslt:controlled-atomic-range:source";
    const STYLESHEET: &str = "urn:fastxslt:controlled-atomic-range:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><xsl:apply-templates select="1 to 1000000000"/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit controlled range source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit controlled range stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile controlled range");
    let mut work_limits = WorkLimits::unbounded();
    work_limits.xpath_operations = 0;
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
        .add(request("controlled-range", "result", SOURCE))
        .expect("admit controlled range request");

    let failure = execute_transform_set(builder.seal())
        .expect_err("control must stop before retaining the hostile range");

    assert_eq!(failure.category, FailureCategory::Limit);
    assert_eq!(failure.work_domain, Some(WorkDomain::XPathOperation));
    assert_eq!(failure.request_id.as_deref(), Some("controlled-range"));
}
