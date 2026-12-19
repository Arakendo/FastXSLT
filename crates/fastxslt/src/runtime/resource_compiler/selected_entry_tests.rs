//! The same explicit entry is present in non-test workbench/WASM builds.
use super::*;
use crate::resources::{ResourceLimits, ResourceSetBuilder};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_for_test;
use crate::xdm::owned_tree_experiment::Document;
use crate::xml::quick_xml_experiment::parse_document;
use crate::xslt::golden_semantics_experiment::{
    ProcessorPolicyStamp, StylesheetPreprocessingStamp,
};

#[path = "selected_axis_dispatch_tests.rs"]
mod selected_axis_dispatch_tests;
#[path = "selected_axis_iteration_tests.rs"]
mod selected_axis_iteration_tests;
#[path = "selected_pattern_tests.rs"]
mod selected_pattern_tests;

const PRINCIPAL: &str = "https://example.invalid/main.xsl";

#[path = "selected_comment_tests.rs"]
mod selected_comment_tests;

#[path = "selected_copy_path_tests.rs"]
mod selected_copy_path_tests;

#[path = "selected_pi_tests.rs"]
mod selected_pi_tests;

#[path = "selected_descendant_iteration_tests.rs"]
mod selected_descendant_iteration_tests;

#[path = "selected_encoding_tests.rs"]
mod selected_encoding_tests;

#[path = "selected_source_global_tests.rs"]
mod selected_source_global_tests;

#[path = "selected_value_breadth_tests.rs"]
mod selected_value_breadth_tests;

fn selected(modules: &[(&str, &str)]) -> Result<StylesheetProgram, ExecutionFailure> {
    selected_at(modules, PRINCIPAL)
}

fn selected_at(
    modules: &[(&str, &str)],
    identity: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    selected_controlled(modules, identity, &mut InvocationControl::unbounded())
}

fn selected_controlled(
    modules: &[(&str, &str)],
    identity: &str,
    control: &mut InvocationControl,
) -> Result<StylesheetProgram, ExecutionFailure> {
    let mut builder = ResourceSetBuilder::new(ResourceLimits::new(8, 32768, 65536));
    for (identity, xml) in modules {
        builder.admit(*identity, xml.as_bytes().to_vec()).unwrap();
    }
    let snapshot = builder.seal();
    let mut resolver =
        SnapshotResolver::new(&snapshot, std::iter::empty(), ResolutionLimits::new(8));
    // No test-only selected setter: the entry itself selects the coherent pair.
    compile_selected_legacy_resource(
        &mut resolver,
        identity,
        StylesheetCompileLimits::new(5, 8, 32768, 8, super::super::XML_LIMITS),
        control,
    )
}

#[test]
fn non_test_selected_entry_uses_legacy_semantics_and_retains_qualification() {
    let principal = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0"><xsl:include href="part.xsl"/><xsl:output method="text"/><xsl:template match="/"><xsl:call-template name="part"/></xsl:template></xsl:stylesheet>"#;
    let part = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="3.0"><xsl:template name="part"><xsl:sequence select="'modern'"><xsl:fallback><xsl:text>legacy</xsl:text></xsl:fallback></xsl:sequence></xsl:template></xsl:stylesheet>"#;
    let program = selected(&[
        (PRINCIPAL, principal),
        ("https://example.invalid/part.xsl", part),
    ])
    .unwrap();
    assert_eq!(program.processor, ProcessorPolicyStamp::Xslt10Reference);
    assert_eq!(
        program.preprocessing,
        StylesheetPreprocessingStamp::StrictXslt10Reference
    );
    // The snapshot/resolver and parsed stylesheet documents have been dropped.
    let source = Document::from_parsed(
        parse_document("urn:source", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    assert_eq!(
        execute_compiled_stylesheet_for_test(&program, &source, "selected-entry").unwrap(),
        "legacy"
    );
}

#[test]
fn non_test_selected_entry_does_not_fall_back_to_baseline_for_guarded_grammar() {
    let principal = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:template match="/"><xsl:value-of select="count(//*[1])"/></xsl:template></xsl:stylesheet>"#;
    let failure = selected(&[(PRINCIPAL, principal)]).unwrap_err();
    assert_eq!(failure.category, FailureCategory::Unsupported);
    assert_eq!(failure.location.as_ref().unwrap().resource, PRINCIPAL);
}

#[test]
fn non_test_selected_entry_refuses_literal_result_stylesheet_as_unsupported() {
    let principal = r#"<out xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xsl:version="1.0">valid simplified stylesheet</out>"#;
    let failure = selected(&[(PRINCIPAL, principal)]).unwrap_err();
    assert_eq!(failure.category, FailureCategory::Unsupported);
    assert_eq!(failure.location.as_ref().unwrap().resource, PRINCIPAL);
}

#[test]
fn non_test_selected_entry_refuses_embedded_principals_and_dependencies() {
    let embedded = r#"<wrapper><xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xml:id="chosen" version="1.0"><xsl:template name="t"><xsl:text>ok</xsl:text></xsl:template></xsl:stylesheet></wrapper>"#;
    let failure = selected_at(
        &[(PRINCIPAL, embedded)],
        "https://example.invalid/main.xsl#chosen",
    )
    .unwrap_err();
    assert_eq!(failure.category, FailureCategory::Unsupported);
    // A principal URI fragment is refused as a resolver base before XML is
    // admitted; there is intentionally no fabricated stylesheet location.
    assert!(failure.location.is_none());
    let principal = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:include href="part.xsl#chosen"/><xsl:template match="/"><xsl:call-template name="t"/></xsl:template></xsl:stylesheet>"#;
    let failure = selected(&[
        (PRINCIPAL, principal),
        ("https://example.invalid/part.xsl", embedded),
    ])
    .unwrap_err();
    assert_eq!(failure.category, FailureCategory::Unsupported);
    assert_eq!(
        failure.location.as_ref().unwrap().resource,
        "https://example.invalid/part.xsl"
    );
}

#[test]
fn non_test_selected_entry_preserves_six_owner_introspection_boundary() {
    for (top, body, control) in [
        ("", r#"<xsl:value-of select="EXPR"/>"#, "'ok'"),
        (
            "",
            r#"<xsl:if test="EXPR"><xsl:text>ok</xsl:text></xsl:if>"#,
            "true()",
        ),
        (
            "",
            r#"<xsl:variable name="v" select="EXPR"/><xsl:value-of select="$v"/>"#,
            "'ok'",
        ),
        (
            r#"<xsl:variable name="v" select="EXPR"/>"#,
            r#"<xsl:value-of select="$v"/>"#,
            "'ok'",
        ),
        (
            "",
            r#"<xsl:param name="v" select="EXPR"/><xsl:value-of select="$v"/>"#,
            "'ok'",
        ),
        (
            r#"<xsl:template name="t"><xsl:param name="v"/><xsl:value-of select="$v"/></xsl:template>"#,
            r#"<xsl:call-template name="t"><xsl:with-param name="v" select="EXPR"/></xsl:call-template>"#,
            "'ok'",
        ),
    ] {
        for version in ["1.0", "2.0"] {
            for expression in [
                control,
                "function-available('document')",
                "element-available('xsl:sequence')",
                "system-property('xsl:vendor')",
            ] {
                let sheet = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{}<xsl:template match="/">{}</xsl:template></xsl:stylesheet>"#,
                    top.replace("EXPR", expression),
                    body.replace("EXPR", expression)
                );
                let result = selected(&[(PRINCIPAL, &sheet)]);
                if expression == control
                    || (version == "1.0"
                        && body == r#"<xsl:value-of select="EXPR"/>"#
                        && expression == "element-available('xsl:sequence')")
                {
                    let program = result.unwrap();
                    assert_eq!(program.processor, ProcessorPolicyStamp::Xslt10Reference);
                } else {
                    let failure = result.unwrap_err();
                    assert_eq!(failure.category, FailureCategory::Unsupported);
                    assert_eq!(failure.location.as_ref().unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn non_test_selected_entry_keeps_processor_reporting_and_error_timing() {
    let source = Document::from_parsed(
        parse_document("urn:source", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:transform xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="system-property('p:version')"/></xsl:template></xsl:transform>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        assert_eq!(
            execute_compiled_stylesheet_for_test(&program, &source, "reporting").unwrap(),
            "1"
        );
    }
    for (condition, succeeds) in [("true()", false), ("false()", true)] {
        let sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0"><xsl:template match="/"><xsl:if test="{condition}"><xsl:value-of select="system-property()"/></xsl:if></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        assert_eq!(
            execute_compiled_stylesheet_for_test(&program, &source, "timing").is_ok(),
            succeeds
        );
    }
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0"><xsl:template match="/"><xsl:if test="false()"><xsl:value-of select="$unbound"/></xsl:if></xsl:template></xsl:stylesheet>"#;
    let failure = selected(&[(PRINCIPAL, sheet)]).unwrap_err();
    assert_eq!(failure.category, FailureCategory::Invalid);
}

#[test]
fn non_test_selected_entry_preserves_budget_cancel_and_recovery() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0"><xsl:output method="text"/><xsl:template match="/"><xsl:text>ok</xsl:text></xsl:template></xsl:stylesheet>"#;
    let mut builder = ResourceSetBuilder::new(ResourceLimits::new(1, 32768, 32768));
    builder.admit(PRINCIPAL, sheet.as_bytes().to_vec()).unwrap();
    let snapshot = builder.seal();
    let compile = |control: &mut InvocationControl| {
        let mut resolver =
            SnapshotResolver::new(&snapshot, std::iter::empty(), ResolutionLimits::new(8));
        compile_selected_legacy_resource(
            &mut resolver,
            PRINCIPAL,
            StylesheetCompileLimits::new(5, 8, 32768, 8, super::super::XML_LIMITS),
            control,
        )
    };
    let mut measured = InvocationControl::unbounded();
    let retained = compile(&mut measured).unwrap();
    let required = measured.consumed(WorkDomain::XdmNode);
    assert!(required > 0);
    for budget in 0..=required {
        let mut limits = WorkLimits::unbounded();
        limits.xdm_nodes = budget;
        let result = compile(&mut InvocationControl::new(
            CancellationToken::new(),
            limits,
        ));
        if budget == required {
            assert!(result.is_ok());
        } else {
            let failure = result.unwrap_err();
            assert_eq!(failure.code, "FXCT0002");
            assert_eq!(failure.category, FailureCategory::Limit);
        }
    }
    let failure =
        compile(&mut InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmNode, 1))
            .unwrap_err();
    assert_eq!(failure.code, "FXCT0001");
    assert_eq!(failure.category, FailureCategory::Cancelled);
    assert_eq!(failure.location.as_ref().unwrap().resource, PRINCIPAL);
    let recovered = compile(&mut InvocationControl::unbounded()).unwrap();
    assert_eq!(recovered.processor, retained.processor);
    let source = Document::from_parsed(
        parse_document("urn:source", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for program in [&retained, &recovered] {
        assert_eq!(
            execute_compiled_stylesheet_for_test(program, &source, "recovery").unwrap(),
            "ok"
        );
    }
}

#[path = "selected_sort_tests.rs"]
mod selected_sort_tests;

#[test]
fn selected_b31_c01_argument_binding_classification() {
    for version in ["1.0", "2.0", "3.0"] {
        for kind in ["param", "variable"] {
            for call in [
                r#"<xsl:call-template name="sink">"#,
                r#"<xsl:apply-templates select="r">"#,
            ] {
                let close = if call.contains("call-template") {
                    "</xsl:call-template>"
                } else {
                    "</xsl:apply-templates>"
                };
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:{kind} name="request" select="'global'"/><xsl:template match="/">{call}<xsl:with-param name="p" select="$request"/>{close}</xsl:template><xsl:template name="sink" match="r"><xsl:param name="p" select="'default'"/><xsl:value-of select="$p"/></xsl:template></xsl:stylesheet>"#
                );
                let error = selected(&[(PRINCIPAL, &style)]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
                assert_eq!(error.code, "FXAR0031");
                assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                let missing = style.replace("select=\"$request\"", "select=\"$absent\"");
                let error = selected(&[(PRINCIPAL, &missing)]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Invalid);
                assert_eq!(error.code, "XPST0008");
                let shadow = style.replace(
                    r#"<xsl:template match="/">"#,
                    r#"<xsl:template match="/"><xsl:param name="request" select="'local'"/>"#,
                );
                let program = selected(&[(PRINCIPAL, &shadow)]).unwrap();
                let source = Document::from_parsed(
                    parse_document("urn:c01", b"<r/>", super::super::XML_LIMITS).unwrap(),
                )
                .unwrap();
                assert_eq!(
                    execute_compiled_stylesheet_for_test(&program, &source, "local").unwrap(),
                    "local"
                );
            }
        }
    }
}

#[test]
fn selected_b31_c01_dependency_global_argument_is_not_unbound() {
    let dependency = "https://example.invalid/global.xsl";
    for relation in ["include", "import"] {
        let module = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:param name="request" select="'global'"/></xsl:stylesheet>"#;
        let principal = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0"><xsl:{relation} href="global.xsl"/><xsl:template match="/"><xsl:call-template name="sink"><xsl:with-param name="p" select="$request"/></xsl:call-template></xsl:template><xsl:template name="sink"/></xsl:stylesheet>"#
        );
        let error = selected(&[(PRINCIPAL, &principal), (dependency, module)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported);
        assert_eq!(error.code, "FXAR0031");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_b31_c02_blank_template_names_are_invalid() {
    for version in ["1.0", "2.0", "3.0"] {
        for name in ["", " ", "&#x9;&#xA;&#xD; "] {
            for content in [
                format!(
                    r#"<xsl:template name="{name}">bad</xsl:template><xsl:template match="/">ok</xsl:template>"#
                ),
                format!(
                    r#"<xsl:template match="/"><xsl:call-template name="{name}"/></xsl:template>"#
                ),
                format!(
                    r#"<xsl:template match="/"><xsl:if test="false()"><xsl:call-template name="{name}"/></xsl:if>ok</xsl:template>"#
                ),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{content}</xsl:stylesheet>"#
                );
                let error = selected(&[(PRINCIPAL, &style)]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Invalid);
                assert_eq!(error.code, "FXST1013");
                let location = error.location.unwrap();
                assert_eq!(location.resource, PRINCIPAL);
                assert!(location.span.start < location.span.end);
            }
        }
        let valid = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template name="sink">ok</xsl:template><xsl:template match="/"><xsl:call-template name="sink"/></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &valid)]).unwrap();
        let unicode = selected(&[(PRINCIPAL, &valid.replace("sink", "é"))]).unwrap();
        let source = Document::from_parsed(
            parse_document("urn:c02", b"<r/>", super::super::XML_LIMITS).unwrap(),
        )
        .unwrap();
        assert_eq!(
            execute_compiled_stylesheet_for_test(&compiled, &source, "recovery").unwrap(),
            "ok"
        );
        assert_eq!(
            execute_compiled_stylesheet_for_test(&unicode, &source, "unicode").unwrap(),
            "ok"
        );
    }
}

#[test]
fn selected_b31_c02_dependency_name_provenance() {
    let dependency = "https://example.invalid/names.xsl";
    for relation in ["include", "import"] {
        let principal = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0"><xsl:{relation} href="names.xsl"/><xsl:template match="/">ok</xsl:template></xsl:stylesheet>"#
        );
        let module = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:template name=" "/></xsl:stylesheet>"#;
        let error = selected(&[(PRINCIPAL, &principal), (dependency, module)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Invalid);
        assert_eq!(error.code, "FXST1013");
        assert_eq!(error.location.unwrap().resource, dependency);
    }
}

#[test]
fn selected_childless_global_defaults_and_supplied_parameter() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::runtime_context::InvocationParameter;
    use crate::runtime::golden_runtime_experiment::{
        MultipleMatchPolicy, execute_program_with_parameters, serialize_xml,
    };
    use crate::xdm::atomic_value_experiment::AtomicValue;
    use std::collections::BTreeMap;

    let source = Document::from_parsed(
        parse_document("urn:globals", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let defaults = BTreeMap::new();
    let supplied = BTreeMap::from([
        (
            "p".to_owned(),
            InvocationParameter {
                value: AtomicValue::string("host").into(),
                tunnel: false,
            },
        ),
        (
            "v".to_owned(),
            InvocationParameter {
                value: AtomicValue::string("ignored").into(),
                tunnel: false,
            },
        ),
    ]);
    for version in ["1.0", "2.0", "3.0"] {
        for select in ["", r#"select="''""#] {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:param name="p" {select}/><xsl:variable name="v" {select}/><xsl:template match="/"><out p="{{concat('',$p)}}" v="{{concat('',$v)}}">ok</out></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            let run = |parameters: &BTreeMap<String, InvocationParameter>,
                       control: &mut InvocationControl| {
                let result = execute_program_with_parameters(
                    &compiled,
                    &source,
                    parameters,
                    MultipleMatchPolicy::UseLast,
                    "empty-binding",
                    control,
                )?;
                serialize_xml(&result, &compiled.output, "empty-binding", 1024, control)
            };
            let expected = r#"<out p="" v="">ok</out>"#;
            let mut measured = InvocationControl::unbounded();
            assert_eq!(run(&defaults, &mut measured).unwrap(), expected);
            let used = measured.consumed(WorkDomain::ResultNode);
            assert!(used > 0);
            let limited = |max| {
                InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        result_nodes: max,
                        ..WorkLimits::unbounded()
                    },
                )
            };
            assert_eq!(run(&defaults, &mut limited(used)).unwrap(), expected);
            assert_eq!(
                run(&defaults, &mut limited(used - 1)).unwrap_err().code,
                "FXCT0002"
            );
            assert_eq!(
                run(
                    &supplied,
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::ResultNode, 1)
                )
                .unwrap_err()
                .code,
                "FXCT0001"
            );
            assert_eq!(
                run(&supplied, &mut InvocationControl::unbounded()).unwrap(),
                r#"<out p="host" v="">ok</out>"#
            );
            assert_eq!(
                run(&defaults, &mut InvocationControl::unbounded()).unwrap(),
                expected
            );
        }
    }
}

#[test]
fn selected_childless_global_graph_and_exclusions() {
    let source = Document::from_parsed(
        parse_document("urn:globals", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let child_id = "https://example.invalid/globals.xsl";
    for relation in ["include", "import"] {
        let principal = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:{relation} href="globals.xsl"/><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="/"><out present="{{concat('',$p)}}">ok</out></xsl:template></xsl:stylesheet>"#
        );
        for kind in ["param", "variable"] {
            let module = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0"><xsl:{kind} name="p"/></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &principal), (child_id, &module)]).unwrap();
            assert_eq!(
                execute_compiled_stylesheet_for_test(&compiled, &source, "from-module").unwrap(),
                r#"<out present="">ok</out>"#
            );
            for rejected in [
                format!(r#"<xsl:{kind} name="q:p" xmlns:q="urn:q"/>"#),
                format!(r#"<xsl:{kind} name="p" as="item()"/>"#),
                format!(r#"<xsl:{kind} name="p">text</xsl:{kind}>"#),
                format!(r#"<xsl:{kind} name="p"><xsl:text>value</xsl:text></xsl:{kind}>"#),
                format!(r#"<xsl:{kind} name="p" select="r/node()"/>"#),
            ] {
                let guarded = module.replace(&format!(r#"<xsl:{kind} name="p"/>"#), &rejected);
                let neutral = principal.replace("{concat('',$p)}", "static");
                let err = selected(&[(PRINCIPAL, &neutral), (child_id, &guarded)]).unwrap_err();
                assert_eq!(err.category, FailureCategory::Unsupported, "{rejected}");
                assert_eq!(err.location.unwrap().resource, child_id);
            }
        }
    }
}

#[test]
fn selected_bare_variable_avt_preserves_empty_attributes_and_edition() {
    let source = Document::from_parsed(
        parse_document("urn:avt-source", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for select in ["", r#"select="''""#] {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:param name="p" {select}/><xsl:template match="/"><out p="{{$p}}">ok</out></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            assert_eq!(
                execute_compiled_stylesheet_for_test(&compiled, &source, "present").unwrap(),
                r#"<out p="">ok</out>"#
            );
        }
    }

    // Three punctuation bytes accompany the variable name inside the AVT.
    for size in [4096usize, 4097] {
        let binding = "v".repeat(size - 3);
        let sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:param name="{binding}" select="'edge'"/><xsl:template match="/"><out p="{{${binding}}}">ok</out></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]);
        if size == 4096 {
            assert_eq!(
                execute_compiled_stylesheet_for_test(&compiled.unwrap(), &source, "edge").unwrap(),
                r#"<out p="edge">ok</out>"#
            );
        } else {
            let err = compiled.unwrap_err();
            assert_eq!(err.code, "FXAR0031");
            assert!(sheet[err.location.unwrap().span].starts_with("<out "));
        }
    }
}

#[test]
fn selected_bare_variable_avt_scopes_and_neighbouring_refusals() {
    for version in ["1.0", "2.0", "3.0"] {
        for (declarations, avt) in [
            ("", "{$missing}"),
            ("", "{$later}"),
            (
                r#"<xsl:if test="true()"><xsl:variable name="branch" select="'local'"/></xsl:if>"#,
                "{$branch}",
            ),
            ("", "{$q:p}"),
            ("", "{$}"),
            ("", "{$p"),
            ("", "a{$p}"),
            ("", "{$p}b"),
            ("", "{$p}{$p}"),
            ("", "{$p + 1}"),
        ] {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:q="urn:other" version="{version}"><xsl:param name="p" select="'global'"/><xsl:template match="/">{declarations}<out p="{avt}"/><xsl:variable name="later" select="'local'"/></xsl:template></xsl:stylesheet>"#
            );
            let err = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
            assert_eq!(err.code, "FXAR0031", "{avt}");
            assert_eq!(err.category, FailureCategory::Unsupported);
            let location = err.location.unwrap();
            assert_eq!(location.resource, PRINCIPAL);
            assert!(sheet[location.span].starts_with("<out "), "{avt}");
        }
    }
}

fn compiler_program(sheet: &str, is_selected: bool) -> StylesheetProgram {
    if is_selected {
        selected(&[(PRINCIPAL, sheet)]).unwrap()
    } else {
        let document = Document::from_parsed(
            parse_document(PRINCIPAL, sheet.as_bytes(), super::super::XML_LIMITS).unwrap(),
        )
        .unwrap();
        crate::compile::golden_stylesheet_experiment::compile_stylesheet(&document).unwrap()
    }
}

#[test]
fn context_attribute_retention_charges_each_owned_copy() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::{ResultNode, execute_program};

    for (selected_profile, body) in [
        (false, r#"<out a="{.}" b="{.}"/>"#),
        (true, r#"<out a="{.}" b="{.}"/>"#),
        (
            false,
            r#"<out a="{.}"><xsl:attribute name="b"><xsl:value-of select="."/></xsl:attribute></out>"#,
        ),
    ] {
        let sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
        );
        let program = compiler_program(&sheet, selected_profile);
        for (xml, expected) in [("<r>é<s>中</s><!--ignored-->😀</r>", "é中😀"), ("<r/>", "")]
        {
            let source = Document::from_parsed(
                parse_document(
                    "urn:attribute-source",
                    xml.as_bytes(),
                    super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            let run = |control: &mut InvocationControl| {
                execute_program(&program, &source, "context-retention", control)
            };
            let limited = |result_text_bytes| {
                InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        result_text_bytes,
                        ..WorkLimits::unbounded()
                    },
                )
            };
            let total = 2 * expected.len();
            if total > 0 {
                for cap in [0, expected.len(), total - 1] {
                    let err = run(&mut limited(cap)).unwrap_err();
                    assert_eq!(err.code, "FXCT0002");
                    assert_eq!(err.work_domain, Some(WorkDomain::ResultTextByte));
                    assert_eq!(err.request_id.as_deref(), Some("context-retention"));
                }
                let mut cancelled = InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::ResultTextByte, 0);
                assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
            }
            let mut control = limited(total);
            let tree = run(&mut control).unwrap();
            let [ResultNode::Element { attributes, .. }] = tree.children.as_slice() else {
                panic!("expected one element")
            };
            assert_eq!(attributes.len(), 2);
            assert!(attributes.iter().all(|attr| attr.value == expected));
            assert_eq!(control.consumed(WorkDomain::ResultTextByte), total);
        }
    }
}

#[test]
fn literal_and_variable_attribute_retention_uses_result_text_budget() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::{
        MultipleMatchPolicy, ResultNode, execute_program_with_parameters,
        runtime_context::InvocationParameter,
    };
    use crate::xdm::atomic_value_experiment::AtomicValue;
    use std::collections::BTreeMap;

    let source = Document::from_parsed(
        parse_document("urn:attribute-source", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for (is_selected, avt, prefix, suffix) in [
        (false, "é中😀", "", ""),
        (true, "é中😀", "", ""),
        (false, "", "", ""),
        (true, "", "", ""),
        (false, "{$p}", "", ""),
        (true, "{$p}", "", ""),
        (false, "{concat('',$p)}", "", ""),
        (true, "{concat('',$p)}", "", ""),
        (true, "{concat('λ',$p)}", "λ", ""),
        (false, "pre{concat('λ',$p)}終", "preλ", "終"),
    ] {
        for (local_binding, shadow_value) in [
            ("", None),
            ("<xsl:variable name='p' select=\"'L'\"/>", Some("L")),
        ] {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:param name="p" select="''"/><xsl:template match="/">{local_binding}<out a="{avt}"/></xsl:template></xsl:stylesheet>"#
            );
            let program = compiler_program(&sheet, is_selected);
            let run = |host: &str, control: &mut InvocationControl| {
                let parameters = BTreeMap::from([(
                    "p".to_owned(),
                    InvocationParameter {
                        value: AtomicValue::string(host).into(),
                        tunnel: false,
                    },
                )]);
                let tree = execute_program_with_parameters(
                    &program,
                    &source,
                    &parameters,
                    MultipleMatchPolicy::UseLast,
                    "attribute-retention",
                    control,
                )?;
                let [
                    ResultNode::Element {
                        attributes,
                        children,
                        ..
                    },
                ] = tree.children.as_slice()
                else {
                    panic!("expected a single result element");
                };
                let [attribute] = attributes.as_slice() else {
                    panic!("expected one attribute, even for the empty string");
                };
                assert_eq!(attribute.name.local, "a");
                assert!(children.is_empty());
                Ok::<_, ExecutionFailure>(attribute.value.clone())
            };
            let limited = |cap| {
                InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        result_text_bytes: cap,
                        ..WorkLimits::unbounded()
                    },
                )
            };
            for host in ["é中😀", "", "β"] {
                let expected = if avt.contains('{') {
                    format!("{prefix}{}{suffix}", shadow_value.unwrap_or(host))
                } else {
                    avt.to_owned()
                };
                if !expected.is_empty() {
                    for cap in [0, expected.len() - 1] {
                        let err = run(host, &mut limited(cap)).unwrap_err();
                        assert_eq!(err.code, "FXCT0002", "{avt} limit={cap}");
                        assert_eq!(err.work_domain, Some(WorkDomain::ResultTextByte));
                        assert_eq!(err.request_id.as_deref(), Some("attribute-retention"));
                    }
                    let mut cancelled = InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::ResultTextByte, 0);
                    let err = run(host, &mut cancelled).unwrap_err();
                    assert_eq!(err.code, "FXCT0001");
                    assert_eq!(err.work_domain, Some(WorkDomain::ResultTextByte));
                }
                let mut exact = limited(expected.len());
                assert_eq!(run(host, &mut exact).unwrap(), expected, "{avt}");
                assert_eq!(exact.consumed(WorkDomain::ResultTextByte), expected.len());
            }
        }
    }
}

#[test]
fn selected_global_positive_integer_type_and_parameter_isolation() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::{
        MultipleMatchPolicy, execute_program_with_parameters,
        runtime_context::{
            GlobalDocumentContext, InvocationParameter, materialize_global_defaults,
        },
        serialize_xml,
    };
    use crate::xdm::atomic_value_experiment::{AtomicValue, BuiltinAtomicType};
    use std::collections::BTreeMap;

    let source = Document::from_parsed(
        parse_document("urn:integer-source", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let defaults = BTreeMap::new();
    let supplied = ["v", "p"]
        .map(|name| {
            (
                name.to_owned(),
                InvocationParameter {
                    value: AtomicValue::string("from-host").into(),
                    tunnel: false,
                },
            )
        })
        .into_iter()
        .collect();
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:variable name="v" select="000000000000007"/><xsl:param name="p" select="999999999999999"/><xsl:template match="/"><xsl:value-of select="$v"/>|<xsl:value-of select="$p"/></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        for (parameters, p_type, p_value) in [
            (&defaults, BuiltinAtomicType::Integer, "999999999999999"),
            (&supplied, BuiltinAtomicType::String, "from-host"),
            (&defaults, BuiltinAtomicType::Integer, "999999999999999"),
        ] {
            let globals = materialize_global_defaults(
                &compiled,
                Some(&source),
                parameters,
                "integer-default",
                &GlobalDocumentContext {
                    multiple_match_policy: MultipleMatchPolicy::UseLast,
                    resource_snapshot: None,
                    denied_resources: None,
                    dynamic_documents: &std::cell::RefCell::default(),
                },
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            assert_eq!(
                globals.atomics["v"].atomic_type(),
                BuiltinAtomicType::Integer
            );
            assert_eq!(globals.atomics["v"].lexical(), "7");
            assert_eq!(globals.atomics["p"].atomic_type(), p_type);
            assert_eq!(globals.atomics["p"].lexical(), p_value);
            let run = |control: &mut InvocationControl| {
                let result = execute_program_with_parameters(
                    &compiled,
                    &source,
                    parameters,
                    MultipleMatchPolicy::UseLast,
                    "integer-binding",
                    control,
                )?;
                serialize_xml(&result, &compiled.output, "integer-binding", 1024, control)
            };
            let expected = format!("7|{p_value}");
            for limit in [0, expected.len() - 1, expected.len()] {
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        serialized_bytes: limit,
                        ..WorkLimits::unbounded()
                    },
                );
                if limit == expected.len() {
                    assert_eq!(run(&mut control).unwrap(), expected);
                } else {
                    assert_eq!(run(&mut control).unwrap_err().code, "FXCT0002");
                }
            }
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XsltInstruction, 1);
            assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
            assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), expected);
        }
    }
}

#[test]
fn selected_global_positive_integer_refuses_adjacent_defaults() {
    for kind in ["variable", "param"] {
        for attrs in [
            "name='v' select='0'",
            "name='v' select='000000000000000'",
            "name='v' select='0000000000000001'",
            "name='v' select='1000000000000000'",
            "name='v' select='-2'",
            "name='v' select='+2'",
            "name='v' select='2.5'",
            "name='v' select='1e2'",
            "name='v' select='２'",
            "name='v' select='2 + 2'",
            "name='q:v' xmlns:q='urn:q' select='2'",
            "name='v' as='item()' select='2'",
        ] {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:{kind} {attrs}/><xsl:template match="/"/></xsl:stylesheet>"#
            );
            let err = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
            assert_eq!(err.category, FailureCategory::Unsupported, "{kind} {attrs}");
            assert_eq!(err.location.unwrap().resource, PRINCIPAL);
        }
    }
}

fn global_alias_sheet(declarations: &str, body: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:q="urn:q"><xsl:output method="text"/>{declarations}<xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn selected_global_parameter_alias_preserves_type_scope_and_invocation_isolation() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::{
        MultipleMatchPolicy, execute_program_with_parameters,
        runtime_context::{
            GlobalDocumentContext, InvocationParameter, InvocationParameterValue,
            materialize_global_defaults,
        },
        serialize_xml,
    };
    use crate::xdm::atomic_value_experiment::{AtomicValue, BuiltinAtomicType};
    use std::collections::BTreeMap;

    let source = Document::from_parsed(
        parse_document("urn:alias-source", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let defaults = BTreeMap::new();
    let supplied = [("alias", "ignored"), ("target", "host")]
        .map(|(name, value)| {
            (
                name.to_owned(),
                InvocationParameter {
                    value: AtomicValue::string(value).into(),
                    tunnel: false,
                },
            )
        })
        .into_iter()
        .collect();
    let invalid = BTreeMap::from([(
        "target".to_owned(),
        InvocationParameter {
            value: InvocationParameterValue::AtomicSequence(Vec::new()),
            tunnel: false,
        },
    )]);
    let alias = r#"<xsl:variable name="alias" select="$target"/>"#;
    let target = r#"<xsl:param name="target" select="0007"/>"#;
    let body = r#"<xsl:variable name="target" select="'local'"/><xsl:value-of select="$alias"/>|<xsl:value-of select="$target"/>"#;
    for declarations in [format!("{alias}{target}"), format!("{target}{alias}")] {
        let sheet = global_alias_sheet(&declarations, body);
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let context = GlobalDocumentContext {
            multiple_match_policy: MultipleMatchPolicy::UseLast,
            resource_snapshot: None,
            denied_resources: None,
            dynamic_documents: &std::cell::RefCell::default(),
        };
        let materialize = |parameters| {
            materialize_global_defaults(
                &compiled,
                Some(&source),
                parameters,
                "alias",
                &context,
                &mut InvocationControl::unbounded(),
            )
        };
        assert_eq!(materialize(&invalid).err().unwrap().code, "XTTE0590");
        for (params, kind, lexical) in [
            (&defaults, BuiltinAtomicType::Integer, "7"),
            (&supplied, BuiltinAtomicType::String, "host"),
            (&defaults, BuiltinAtomicType::Integer, "7"),
        ] {
            let globals = materialize(params).unwrap();
            assert_eq!(globals.atomics["alias"].atomic_type(), kind);
            assert_eq!(globals.atomics["alias"].lexical(), lexical);
            let run = |control: &mut InvocationControl| {
                let result = execute_program_with_parameters(
                    &compiled,
                    &source,
                    params,
                    MultipleMatchPolicy::UseLast,
                    "alias",
                    control,
                )?;
                serialize_xml(&result, &compiled.output, "alias", 1024, control)
            };
            let expected = format!("{lexical}|local");
            let limited = |limit| {
                InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        serialized_bytes: limit,
                        ..WorkLimits::unbounded()
                    },
                )
            };
            assert_eq!(
                run(&mut limited(expected.len() - 1)).unwrap_err().code,
                "FXCT0002"
            );
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XsltInstruction, 1);
            assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
            assert_eq!(run(&mut limited(expected.len())).unwrap(), expected);
        }
    }
}

#[test]
fn selected_global_parameter_alias_admission_bounds() {
    let alias =
        |name: &str, target: &str| format!(r#"<xsl:variable name="{name}" select="${target}"/>"#);
    let param = |name: &str| format!(r#"<xsl:param name="{name}" select="'default'"/>"#);
    let check = |decls: &str| selected(&[(PRINCIPAL, &global_alias_sheet(decls, ""))]);
    let longest_dest = "a".repeat(4096);
    let longest_target = "b".repeat(4096);
    let bounded = |name: &str, target: &str| param(target) + &alias(name, target);
    assert!(check(&bounded(&longest_dest, &longest_target)).is_ok());
    for declarations in [
        bounded(&(longest_dest + "a"), "p"),
        bounded("v", &(longest_target + "b")),
        bounded("q:v", "p"),
        bounded("v", "q:p"),
        bounded("&#xe9;", "p"),
        bounded("v", "&#xe9;"),
        alias("v", "missing"),
        alias("v", "v"),
        alias("v", "w") + &alias("w", "v"),
        param("p") + &alias("u", "p") + &alias("v", "u"),
        param("p") + &alias("v", "p") + &alias("w", "p"),
        format!(
            "<xsl:variable name='w' select=\"'text'\"/>{}",
            alias("v", "w")
        ),
        format!(
            "<xsl:variable name='doc' select=\"document('other')\"/>{}",
            alias("v", "doc")
        ),
        param("p") + r#"<xsl:param name="v" select="$p"/>"#,
        param("p") + r#"<xsl:variable name="v" select="$p + 1"/>"#,
        param("p") + r#"<xsl:variable name="v" select="$p"><xsl:text>x</xsl:text></xsl:variable>"#,
    ] {
        let error = check(&declarations).unwrap_err();
        assert_eq!(
            error.category,
            FailureCategory::Unsupported,
            "{declarations}"
        );
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_global_parameter_alias_refuses_graphs_including_leaf_modules() {
    const PART: &str = "https://example.invalid/part.xsl";
    let alias = r#"<xsl:param name="t" select="'default'"/><xsl:variable name="v" select="$t"/>"#;
    for edge in ["include", "import"] {
        let head = format!(r#"<xsl:{edge} href="part.xsl"/>"#);
        let root = |decls: &str| {
            format!(
                r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{head}{decls}<xsl:template match="/"/></xsl:stylesheet>"#
            )
        };
        let part = |decls: &str| {
            format!(
                r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">{decls}</xsl:stylesheet>"#
            )
        };
        for (main, dependency, owner) in [
            (root(alias), part(""), PRINCIPAL),
            (root(""), part(alias), PART),
        ] {
            let error = selected(&[(PRINCIPAL, &main), (PART, &dependency)]).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, owner);
        }
    }
}

#[test]
fn selected_attribute_sets_link_only_after_the_complete_graph_is_available() {
    const PART: &str = "https://example.invalid/part.xsl";
    const LEAF: &str = "https://example.invalid/leaf.xsl";
    let sheet = |body: &str| {
        format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">{body}</xsl:stylesheet>"#
        )
    };
    let source = Document::from_parsed(
        parse_document("urn:source", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let a = r#"<xsl:attribute-set name="s"><xsl:attribute name="a">A</xsl:attribute></xsl:attribute-set>"#;
    let b = r#"<xsl:attribute-set name="s"><xsl:attribute name="b">B</xsl:attribute></xsl:attribute-set>"#;
    let use_set =
        r#"<xsl:template match="/"><out xsl:use-attribute-sets="s">body</out></xsl:template>"#;
    let check = |modules: &[(&str, &str)]| {
        let program = selected(modules).unwrap();
        let result = execute_compiled_stylesheet_for_test(&program, &source, "sets").unwrap();
        assert!(
            result.contains(r#"a="A""#) && result.contains(r#"b="B""#),
            "{result}"
        );
    };
    for kind in ["include", "import"] {
        let edge = format!(r#"<xsl:{kind} href="part.xsl"/>"#);
        check(&[
            (PRINCIPAL, &sheet(&format!("{edge}{a}{use_set}"))),
            (PART, &sheet(b)),
        ]);
        let nested = sheet(&format!(r#"<xsl:{kind} href="leaf.xsl"/>"#));
        check(&[
            (PRINCIPAL, &sheet(&format!("{edge}{a}{b}"))),
            (PART, &nested),
            (LEAF, &sheet(use_set)),
        ]);
        let error = selected(&[(PRINCIPAL, &sheet(&edge)), (PART, &sheet(use_set))]).unwrap_err();
        assert_eq!(error.code, "XTSE0710");
        assert_eq!(error.location.unwrap().resource, PART);
    }
    let mixed = sheet(&format!(
        r#"<xsl:import href="leaf.xsl"/><xsl:include href="part.xsl"/>{use_set}"#
    ));
    check(&[(PRINCIPAL, &mixed), (PART, &sheet(a)), (LEAF, &sheet(b))]);
}

#[test]
fn selected_static_set_references_bound_the_complete_standalone_graph() {
    use super::super::execute_compiled_stylesheet_controlled_for_test as run;
    use crate::execution_control_experiment::WorkDomain;
    let sheet = |body: &str| {
        format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="xml" omit-xml-declaration="yes"/>{body}<xsl:template match="/"><out xsl:use-attribute-sets="a">body</out></xsl:template></xsl:stylesheet>"#
        )
    };
    let a = r#"<xsl:attribute-set name="a" use-attribute-sets=" b "><xsl:attribute name="x">local</xsl:attribute></xsl:attribute-set>"#;
    let b = r#"<xsl:attribute-set name="b" use-attribute-sets="c"/>"#;
    let c = r#"<xsl:attribute-set name="c"><xsl:attribute name="x">base</xsl:attribute><xsl:attribute name="y">Y</xsl:attribute></xsl:attribute-set>"#;
    let extra = r#"<xsl:attribute-set name="b"/>"#;
    let source = Document::from_parsed(
        parse_document("urn:source", b"<r/>", super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let chain = format!("{a}{b}{c}{}", extra.repeat(5));
    let program = selected(&[(PRINCIPAL, &sheet(&chain))]).unwrap();
    let mut cancel = InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultNode, 1);
    assert!(
        run(&program, &source, "cancel", &mut cancel)
            .unwrap_err()
            .contains("FXCT0001")
    );
    let output = execute_compiled_stylesheet_for_test(&program, &source, "reuse").unwrap();
    assert!(
        output.contains(r#"x="local""#) && output.contains(r#"y="Y""#) && !output.contains("base"),
        "{output}"
    );
    for (body, code) in [
        (a.to_owned(), "XTSE0710"),
        (
            format!("{a}{}", b.replace(r#"="c""#, r#"="a""#)),
            "XTSE0720",
        ),
        (format!("{chain}{extra}"), "FXAR0031"),
        (format!("{a}{b}{b}{c}"), "FXAR0031"),
        (format!("{a}{c}").replace(" b ", "b c"), "FXAR0031"),
        (a.replace(" b ", "p:b"), "FXAR0031"),
        (a.replace(" b ", "{b}"), "FXAR0031"),
        (a.replace(" b ", " "), "FXAR0031"),
    ] {
        let err = selected(&[(PRINCIPAL, &sheet(&body))]).unwrap_err();
        assert_eq!(err.code, code, "{body}");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
    let plain = format!(r#"<xsl:attribute-set name="a"/>{}"#, extra.repeat(8));
    selected(&[(PRINCIPAL, &sheet(&plain))]).unwrap();
    let principal = sheet(&format!(r#"<xsl:include href="part.xsl"/>{a}"#)).replace(
        r#"<xsl:output method="xml" omit-xml-declaration="yes"/>"#,
        "",
    );
    let part = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:attribute-set name="b"/></xsl:stylesheet>"#;
    let control = principal.replace(" use-attribute-sets=\" b \"", "");
    selected(&[
        (PRINCIPAL, &control),
        ("https://example.invalid/part.xsl", part),
    ])
    .unwrap();
    assert_eq!(
        selected(&[
            (PRINCIPAL, &principal),
            ("https://example.invalid/part.xsl", part)
        ])
        .unwrap_err()
        .code,
        "FXAR0031"
    );
}

#[test]
fn namespace_alias_remains_guarded_in_module_graphs() {
    let alias = r#"<xsl:namespace-alias stylesheet-prefix="a" result-prefix="xsl"/>"#;
    let sheet = |content: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0"
        xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:a="urn:a">
        {content}</xsl:stylesheet>"#
        )
    };
    for kind in ["include", "import"] {
        let link = format!("<xsl:{kind} href='dep.xsl'/>");
        let body = format!("{alias}<xsl:template match='/'><a:item/></xsl:template>");
        for (main, dep) in [
            (sheet(&link), sheet(&body)),
            (sheet(&format!("{link}{body}")), sheet("")),
        ] {
            let error = selected(&[
                (PRINCIPAL, &main),
                ("https://example.invalid/dep.xsl", &dep),
            ])
            .unwrap_err();
            assert_eq!(error.code, "FXAR0031");
        }
    }
}

#[path = "selected_qualified_literal_tests.rs"]
mod selected_qualified_literal_tests;

#[path = "selected_child_avt_tests.rs"]
mod selected_child_avt_tests;
