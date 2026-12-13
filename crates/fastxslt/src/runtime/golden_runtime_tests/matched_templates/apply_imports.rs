use super::{
    ResourceLimits, ResourceSetBuilder, StylesheetCompileLimits, TransformSetBuilder, XML_LIMITS,
    compile_resource, compile_resource_with_denied_and_limits, execute_transform_set, policy,
    request,
};

#[test]
fn principal_root_template_preserves_matched_rule_context_for_apply_imports() {
    const SOURCE: &str = "urn:fastxslt:root-apply-imports:source";
    const PRINCIPAL: &str = "https://example.invalid/root-apply-imports/main.xsl";
    const IMPORTED: &str = "https://example.invalid/root-apply-imports/imported.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="imported.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-imports/></out></xsl:template></xsl:stylesheet>"#;
    let imported = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="/"><imported/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 24_576));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(PRINCIPAL, principal.to_vec())
        .expect("admit principal stylesheet");
    resources
        .admit(IMPORTED, imported.to_vec())
        .expect("admit imported stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile import graph");
    assert!(program.root_template.is_none());
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("root-import", "root-import-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute import graph");

    assert_eq!(
        results.by_request["root-import"].serialized,
        "<out><imported></imported></out>"
    );
}

#[test]
fn apply_imports_executes_a_simplified_imported_root_template() {
    const SOURCE: &str = "urn:fastxslt:simplified-root-import:source";
    const PRINCIPAL: &str = "https://example.invalid/simplified-root-import/main.xsl";
    const IMPORTED: &str = "https://example.invalid/simplified-root-import/imported.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="imported.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out/><xsl:apply-imports/></xsl:template></xsl:stylesheet>"#;
    let imported =
        br#"<imported xsl:version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"/>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(3, 8_192, 24_576));
    resources
        .admit(SOURCE, b"<doc/>".to_vec())
        .expect("admit source");
    resources
        .admit(PRINCIPAL, principal.to_vec())
        .expect("admit principal stylesheet");
    resources
        .admit(IMPORTED, imported.to_vec())
        .expect("admit imported stylesheet");
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile import graph");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "simplified-root-import",
            "simplified-root-import-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute import graph");

    assert_eq!(
        results.by_request["simplified-root-import"].serialized,
        "<out></out><imported></imported>"
    );
}

#[test]
fn apply_imports_does_not_cross_into_a_sibling_import_branch() {
    const SOURCE: &str = "urn:fastxslt:apply-imports-branch:source";
    const PRINCIPAL: &str = "https://example.invalid/apply-imports-branch/main.xsl";
    const FIRST: &str = "https://example.invalid/apply-imports-branch/first.xsl";
    const NESTED: &str = "https://example.invalid/apply-imports-branch/nested.xsl";
    const SECOND: &str = "https://example.invalid/apply-imports-branch/second.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="first.xsl"/><xsl:import href="second.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:apply-templates select="foo"/></out></xsl:template><xsl:template match="foo"><A><xsl:apply-imports/></A></xsl:template><xsl:template match="bar"><top/></xsl:template></xsl:stylesheet>"#;
    let first = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="nested.xsl"/><xsl:template match="foo"><B><xsl:apply-imports/></B></xsl:template><xsl:template match="bar"><first/></xsl:template></xsl:stylesheet>"#;
    let nested = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="foo"><C/></xsl:template><xsl:template match="bar"><nested/></xsl:template></xsl:stylesheet>"#;
    let second = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="foo"><D><xsl:apply-imports/></D></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(5, 8_192, 40_960));
    for (identity, bytes) in [
        (SOURCE, b"<foo><bar/></foo>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (FIRST, first.as_slice()),
        (NESTED, nested.as_slice()),
        (SECOND, second.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile nested import graph");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("branch-import", "branch-import-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute nested import graph");

    assert_eq!(
        results.by_request["branch-import"].serialized,
        "<out><A><D><top></top></D></A></out>"
    );
}

#[test]
fn apply_imports_traverses_a_four_level_import_chain() {
    const SOURCE: &str = "urn:fastxslt:deep-import:source";
    const PRINCIPAL: &str = "https://example.invalid/deep-import/main.xsl";
    const LEVEL_1: &str = "https://example.invalid/deep-import/level-1.xsl";
    const LEVEL_2: &str = "https://example.invalid/deep-import/level-2.xsl";
    const LEVEL_3: &str = "https://example.invalid/deep-import/level-3.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="level-1.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="foo"><A><xsl:apply-imports/></A></xsl:template></xsl:stylesheet>"#;
    let level_1 = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="level-2.xsl"/><xsl:template match="foo"><B><xsl:apply-imports/></B></xsl:template></xsl:stylesheet>"#;
    let level_2 = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="level-3.xsl"/><xsl:template match="foo"><C><xsl:apply-imports/></C></xsl:template></xsl:stylesheet>"#;
    let level_3 = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="foo"><D/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(5, 8_192, 40_960));
    for (identity, bytes) in [
        (SOURCE, b"<foo/>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (LEVEL_1, level_1.as_slice()),
        (LEVEL_2, level_2.as_slice()),
        (LEVEL_3, level_3.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource_with_denied_and_limits(
        &snapshot,
        PRINCIPAL,
        std::iter::empty(),
        StylesheetCompileLimits::new(3, 4, 32_768, 4, XML_LIMITS),
    )
    .expect("compile deep import chain");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("deep-import", "deep-import-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute deep import chain");

    assert_eq!(
        results.by_request["deep-import"].serialized,
        "<A><B><C><D></D></C></B></A>"
    );
}

#[test]
fn deep_sibling_import_branches_keep_disjoint_precedence_bands() {
    const SOURCE: &str = "urn:fastxslt:deep-sibling-import:source";
    const PRINCIPAL: &str = "https://example.invalid/deep-sibling-import/main.xsl";
    const FIRST: &str = "https://example.invalid/deep-sibling-import/first.xsl";
    const FIRST_NESTED: &str = "https://example.invalid/deep-sibling-import/first-nested.xsl";
    const FIRST_LEAF: &str = "https://example.invalid/deep-sibling-import/first-leaf.xsl";
    const SECOND: &str = "https://example.invalid/deep-sibling-import/second.xsl";
    const SECOND_NESTED: &str = "https://example.invalid/deep-sibling-import/second-nested.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="first.xsl"/><xsl:import href="second.xsl"/><xsl:output omit-xml-declaration="yes"/><xsl:template match="foo"><main><xsl:apply-imports/></main></xsl:template></xsl:stylesheet>"#;
    let first = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="first-nested.xsl"/><xsl:template match="foo"><first><xsl:apply-imports/></first></xsl:template></xsl:stylesheet>"#;
    let first_nested = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="first-leaf.xsl"/><xsl:template match="foo"><first-nested><xsl:apply-imports/></first-nested></xsl:template></xsl:stylesheet>"#;
    let first_leaf = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="foo"><first-leaf/></xsl:template></xsl:stylesheet>"#;
    let second = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="second-nested.xsl"/><xsl:template match="foo"><second><xsl:apply-imports/></second></xsl:template></xsl:stylesheet>"#;
    let second_nested = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="foo"><second-nested/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(7, 8_192, 57_344));
    for (identity, bytes) in [
        (SOURCE, b"<foo/>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (FIRST, first.as_slice()),
        (FIRST_NESTED, first_nested.as_slice()),
        (FIRST_LEAF, first_leaf.as_slice()),
        (SECOND, second.as_slice()),
        (SECOND_NESTED, second_nested.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource_with_denied_and_limits(
        &snapshot,
        PRINCIPAL,
        std::iter::empty(),
        StylesheetCompileLimits::new(3, 6, 49_152, 6, XML_LIMITS),
    )
    .expect("compile deep sibling import graph");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request(
            "deep-sibling-import",
            "deep-sibling-import-result",
            SOURCE,
        ))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute deep sibling import graph");

    assert_eq!(
        results.by_request["deep-sibling-import"].serialized,
        "<main><second><second-nested></second-nested></second></main>"
    );
}

#[test]
fn apply_imports_from_including_module_sees_imports_declared_by_include() {
    const SOURCE: &str = "urn:fastxslt:included-import:source";
    const PRINCIPAL: &str = "https://example.invalid/included-import/main.xsl";
    const INCLUDED: &str = "https://example.invalid/included-import/included.xsl";
    const IMPORTED: &str = "https://example.invalid/included-import/imported.xsl";
    let principal = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output omit-xml-declaration="yes"/><xsl:include href="included.xsl"/><xsl:template match="/"><out><xsl:apply-templates select="foo"/></out></xsl:template><xsl:template match="foo"><main><xsl:apply-imports/></main></xsl:template></xsl:stylesheet>"#;
    let included = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:import href="imported.xsl"/><xsl:template match="foo"><included/></xsl:template></xsl:stylesheet>"#;
    let imported = br#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:template match="foo"><imported/></xsl:template></xsl:stylesheet>"#;
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(4, 8_192, 32_768));
    for (identity, bytes) in [
        (SOURCE, b"<foo/>".as_slice()),
        (PRINCIPAL, principal.as_slice()),
        (INCLUDED, included.as_slice()),
        (IMPORTED, imported.as_slice()),
    ] {
        resources
            .admit(identity, bytes.to_vec())
            .expect("admit resource");
    }
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, PRINCIPAL).expect("compile included import graph");
    let mut builder = TransformSetBuilder::new(snapshot, program, 1, policy(8_192));
    builder
        .add(request("included-import", "included-import-result", SOURCE))
        .expect("admit request");

    let results = execute_transform_set(builder.seal()).expect("execute included import graph");

    assert_eq!(
        results.by_request["included-import"].serialized,
        "<out><main><imported></imported></main></out>"
    );
}
