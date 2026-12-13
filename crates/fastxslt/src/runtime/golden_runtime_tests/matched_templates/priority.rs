use super::{
    BTreeMap, CancellationToken, FailureCategory, InvocationEntry, MultipleMatchPolicy,
    ResourceLimits, ResourceSetBuilder, TransformRequest, TransformSetBuilder, compile_resource,
    execute_transform_set, policy, request,
};

#[test]
fn named_processing_instruction_pattern_outranks_generic_node_test() {
    const SOURCE: &str = "urn:fastxslt:named-pi-pattern:source";
    const STYLESHEET: &str = "urn:fastxslt:named-pi-pattern:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="//processing-instruction()"/></out></xsl:template><xsl:template match="processing-instruction()"><generic/></xsl:template><xsl:template match="processing-instruction('work')"><named><xsl:value-of select="name()"/></named></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><?other no?><?work yes?></doc>".to_vec())
        .expect("admit source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile stylesheet");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("named-pi-pattern", "result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute stylesheet");

    assert_eq!(
        results.by_request["named-pi-pattern"].serialized,
        "<out><generic></generic><named>work</named></out>"
    );
}

#[test]
fn union_alternatives_apply_their_individual_default_priorities() {
    const SOURCE: &str = "urn:fastxslt:union-default-priority:source";
    const STYLESHEET: &str = "urn:fastxslt:union-default-priority:stylesheet";
    let stylesheet =
        br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:template match="/"><out><xsl:apply-templates select="//text()"/></out></xsl:template>
      <xsl:template match="text() | chapter/text()"><union/></xsl:template>
      <xsl:template match="text()"><fallback/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc>outer<chapter>inner</chapter></doc>".to_vec())
        .expect("admit union-priority source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit union-priority stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile individual union-alternative priorities");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("union-default-priority", "result", SOURCE))
        .expect("admit union-priority request");
    let results = execute_transform_set(builder.seal())
        .expect("execute individual union-alternative priorities");
    assert_eq!(
        results.by_request["union-default-priority"].serialized,
        "<out><fallback></fallback><union></union></out>"
    );
}

#[test]
fn xslt10_template_priority_uses_double_precision_before_source_order() {
    const SOURCE: &str = "urn:fastxslt:xslt10-rounded-priority:source";
    const STYLESHEET: &str = "urn:fastxslt:xslt10-rounded-priority:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:template match="/"><out><xsl:apply-templates select="doc/item"/></out></xsl:template>
      <xsl:template match="item" priority="1.222222222222222222"><wrong/></xsl:template>
      <xsl:template match="item" priority="1.222222222222222221"><rounded-equal-later/></xsl:template>
    </xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc><item/></doc>".to_vec())
        .expect("admit XSLT 1.0 rounded-priority source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit XSLT 1.0 rounded-priority stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET)
        .expect("compile XSLT 1.0 double-precision priorities");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("xslt10-rounded-priority", "result", SOURCE))
        .expect("admit XSLT 1.0 rounded-priority request");
    let results = execute_transform_set(builder.seal())
        .expect("execute XSLT 1.0 double-precision priorities");
    assert_eq!(
        results.by_request["xslt10-rounded-priority"].serialized,
        "<out><rounded-equal-later></rounded-equal-later></out>"
    );
}

#[test]
fn attribute_name_predicate_outranks_exact_name_pattern() {
    const SOURCE: &str = "urn:fastxslt:attribute-name-pattern:source";
    const STYLESHEET: &str = "urn:fastxslt:attribute-name-pattern:stylesheet";
    let stylesheet = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="doc/@*"/></out></xsl:template><xsl:template match="@*[name()='x1']"><correct/></xsl:template><xsl:template match="@x1"><wrong/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 8_192, 16_384));
    resources
        .admit(SOURCE, b"<doc x1=\"value\"/>".to_vec())
        .expect("admit attribute-name source");
    resources
        .admit(STYLESHEET, stylesheet.to_vec())
        .expect("admit attribute-name stylesheet");
    let snapshot = resources.seal();
    let program =
        compile_resource(&snapshot, STYLESHEET).expect("compile attribute-name predicate");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("attribute-name", "result", SOURCE))
        .expect("admit attribute-name request");
    let results = execute_transform_set(builder.seal()).expect("execute attribute-name predicate");
    assert_eq!(
        results.by_request["attribute-name"].serialized,
        "<out><correct></correct></out>"
    );
}

#[test]
fn mode_owned_multiple_match_failure_overrides_host_recovery() {
    const SOURCE: &str = "urn:fastxslt:mode-multiple-match:source";
    const STYLESHEET: &str = "urn:fastxslt:mode-multiple-match:stylesheet";
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(2, 4_096, 8_192));
    resources
        .admit(SOURCE, b"<doc><para>text<foo/></para></doc>".to_vec())
        .expect("admit ambiguous mode source");
    resources
        .admit(
            STYLESHEET,
            br#"<xsl:stylesheet version="3.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:mode name="c" on-multiple-match="fail"/><xsl:template match="/" mode="c"><xsl:apply-templates mode="c"/></xsl:template><xsl:template match="para[foo]" mode="c"><a/></xsl:template><xsl:template match="para[text()]" mode="c"><b/></xsl:template></xsl:stylesheet>"#.to_vec(),
        )
        .expect("admit ambiguous mode stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, STYLESHEET).expect("compile mode-owned fail policy");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(4_096))
        .with_multiple_match_policy(MultipleMatchPolicy::UseLast);
    builder
        .add(TransformRequest {
            identity: "ambiguous-mode".to_owned(),
            result_identity: "ambiguous-mode-result".to_owned(),
            entry: InvocationEntry::InitialMode {
                resource: SOURCE.to_owned(),
                name: "c".to_owned(),
            },
            parameters: BTreeMap::new(),
            cancellation: CancellationToken::new(),
            cancellation_fault: None,
        })
        .expect("admit ambiguous mode request");

    let failure = execute_transform_set(builder.seal())
        .expect_err("mode-owned fail policy must reject distinct equal-rank rules");
    assert_eq!(failure.code, "XTDE0540");
    assert_eq!(failure.category, FailureCategory::Invalid);
    assert_eq!(failure.request_id.as_deref(), Some("ambiguous-mode"));
    assert!(failure.location.is_some());
}
