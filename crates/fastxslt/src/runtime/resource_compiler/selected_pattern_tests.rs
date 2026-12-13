//! Shared node-kind pattern preflight before selected admission.
use super::*;

fn fixture(root: &str, body: &str) -> (StylesheetProgram, Document) {
    let source = Document::from_parsed(
        parse_document(
            "urn:b17:source",
            b"<r a='v'/>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="3.0">
        <xsl:output method="text"/>
        <xsl:variable name="t"><r a="v">text</r></xsl:variable>
        <xsl:template match="/">ROOT</xsl:template>
        <xsl:template match="r" priority="2">BODY</xsl:template>
        <xsl:template match="@*"><xsl:text>A</xsl:text></xsl:template>
        <xsl:template match="node()" priority="1"><xsl:text>N</xsl:text></xsl:template>
        </xsl:stylesheet>"#
        .replace("ROOT", root)
        .replace("BODY", body);
    let style = Document::from_parsed(
        parse_document(
            "urn:b17:style",
            xml.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let compiled =
        crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap();
    (compiled, source)
}

#[test]
fn b17_node_pattern_temporary_attribute_dispatch_is_explicitly_unsupported() {
    let (compiled, source) = fixture(
        r#"<xsl:apply-templates select="r"/><xsl:apply-templates select="$t/r"/>"#,
        r#"<xsl:apply-templates select="@*"/>"#,
    );
    let error = execute_compiled_stylesheet_for_test(&compiled, &source, "b17-parity").unwrap_err();
    assert!(error.contains("FXRT0007"), "{error}");
    assert!(error.contains("Unsupported"), "{error}");
    assert!(error.contains("urn:b17:style"), "{error}");
    assert!(!error.contains("XPDY0002"), "{error}");
}

#[test]
fn b17_node_pattern_dispatch_controls_and_recovery() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    for (root, body, expected) in [
        (
            r#"<xsl:apply-templates select="r"/>"#,
            r#"<xsl:apply-templates select="@*"/>"#,
            "A",
        ),
        (
            r#"<xsl:apply-templates select="$t/r"/>"#,
            "<xsl:apply-templates/>",
            "N",
        ),
    ] {
        let (compiled, source) = fixture(root, body);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(
            execute(&compiled, &source, "measure", &mut measured).unwrap(),
            expected
        );
        for domain in [WorkDomain::XsltTemplateCandidate, WorkDomain::ResultNode] {
            let required = measured.consumed(domain);
            assert!(required > 0);
            for budget in [required - 1, required] {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::XsltTemplateCandidate => limits.xslt_template_candidates = budget,
                    WorkDomain::ResultNode => limits.result_nodes = budget,
                    _ => unreachable!(),
                }
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
                    &mut InvocationControl::new(CancellationToken::new(), limits),
                );
                if budget == required {
                    assert_eq!(result.unwrap(), expected);
                } else {
                    assert!(result.unwrap_err().contains("FXCT0002"));
                }
            }
        }
        let mut cancelled = InvocationControl::unbounded().cancelling_after_template_candidates(1);
        assert!(
            execute(&compiled, &source, "cancel", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &compiled,
                &source,
                "recover",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn selected_b17_simple_node_kind_patterns() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:b17:kinds",
            b"<r>text<!--c--><?pi data?><e/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates/></xsl:template>
        <xsl:template match="r"><xsl:apply-templates/></xsl:template>
        <xsl:template match="node()"><xsl:text>N</xsl:text></xsl:template>
        <xsl:template match="comment()"><xsl:text>C</xsl:text></xsl:template>
        <xsl:template match="processing-instruction()"><xsl:text>P</xsl:text></xsl:template>
        </xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        assert_eq!(program.processor, ProcessorPolicyStamp::Xslt10Reference);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(
            execute(&program, &source, "kinds", &mut measured).unwrap(),
            "NCPN"
        );
        for domain in [WorkDomain::XsltTemplateCandidate, WorkDomain::ResultNode] {
            let used = measured.consumed(domain);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::XsltTemplateCandidate => limits.xslt_template_candidates = limit,
                    WorkDomain::ResultNode => limits.result_nodes = limit,
                    _ => unreachable!(),
                }
                let result = execute(
                    &program,
                    &source,
                    "limit",
                    &mut InvocationControl::new(CancellationToken::new(), limits),
                );
                if limit == used {
                    assert_eq!(result.unwrap(), "NCPN");
                } else {
                    assert!(result.unwrap_err().contains("FXCT0002"));
                }
            }
        }
        let mut cancelled = InvocationControl::unbounded().cancelling_after_template_candidates(1);
        assert!(
            execute(&program, &source, "cancel", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &program,
                &source,
                "recovery",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "NCPN"
        );
        for excluded in [
            "@a[1]",
            "processing-instruction('pi')|text()",
            "node()[1]",
            "comment()[1]",
        ] {
            let refused = sheet.replace("match=\"node()\"", &format!("match=\"{excluded}\""));
            let error = selected(&[(PRINCIPAL, &refused)]).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b17_child_kind_dispatch() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let input = Document::from_parsed(
        parse_document(
            "urn:child-kinds",
            b"<r>text<!--c--><?pi v?><e/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("node()", "TCPE"),
            ("text()", "T"),
            ("comment()", "C"),
            ("processing-instruction()", "P"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r"/></xsl:template><xsl:template match="r"><xsl:apply-templates select="{selection}" mode="visit"/></xsl:template><xsl:template match="text()" mode="visit">T</xsl:template><xsl:template match="comment()" mode="visit">C</xsl:template><xsl:template match="processing-instruction()" mode="visit">P</xsl:template><xsl:template match="e" mode="visit">E</xsl:template><xsl:template match="node()">wrong-mode</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &input, "kinds", &mut measured).unwrap(),
                expected
            );
            for domain in [WorkDomain::XsltTemplateCandidate, WorkDomain::ResultNode] {
                let used = measured.consumed(domain);
                assert!(used > 0);
                for limit in [used - 1, used] {
                    let mut limits = WorkLimits::unbounded();
                    match domain {
                        WorkDomain::XsltTemplateCandidate => {
                            limits.xslt_template_candidates = limit;
                        }
                        WorkDomain::ResultNode => limits.result_nodes = limit,
                        _ => unreachable!(),
                    }
                    let result = execute(
                        &compiled,
                        &input,
                        "limit",
                        &mut InvocationControl::new(CancellationToken::new(), limits),
                    );
                    if limit == used {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        assert!(result.unwrap_err().contains("FXCT0002"));
                    }
                }
            }
            let mut cancelled =
                InvocationControl::unbounded().cancelling_after_template_candidates(1);
            assert!(
                execute(&compiled, &input, "cancel", &mut cancelled)
                    .unwrap_err()
                    .contains("FXCT0001")
            );
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            if selection == "node()" {
                for excluded in [
                    "node()[1]",
                    "processing-instruction('pi')",
                    "r/node()",
                    "@*[last()]",
                    "namespace::*",
                    "$t",
                ] {
                    let refused =
                        xml.replace("select=\"node()\"", &format!("select=\"{excluded}\""));
                    assert!(selected(&[(PRINCIPAL, &refused)]).is_err(), "{excluded}");
                }
            }
        }
    }
}

#[test]
fn selected_b17_child_kind_iteration() {
    use crate::execution_control_experiment::{CancellationToken, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let input = child_kind_iteration_input();
    for version in ["1.0", "2.0", "3.0"] {
        for (outer, selection, expected) in [
            (false, "comment()", "1/2:a;2/2:z;"),
            (false, "processing-instruction()", "1/1:b;"),
            (false, "text()", ""),
            (true, "node()", "1/4:t;2/4:c;3/4:d;4/4:;"),
            (true, "text()", "1/1:t;"),
            (true, "comment()", "1/1:c;"),
            (true, "processing-instruction()", "1/1:d;"),
        ] {
            let body = format!(
                r#"<xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each>"#
            );
            let body = if outer {
                format!(r#"<xsl:for-each select="r">{body}</xsl:for-each>"#)
            } else {
                body
            };
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "kinds",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            if selection == "node()" {
                let mut measured = InvocationControl::unbounded();
                execute(&compiled, &input, "measure", &mut measured).unwrap();
                let used =
                    measured.consumed(crate::execution_control_experiment::WorkDomain::ResultNode);
                for limit in [used - 1, used] {
                    let mut limits = WorkLimits::unbounded();
                    limits.result_nodes = limit;
                    let result = execute(
                        &compiled,
                        &input,
                        "limit",
                        &mut InvocationControl::new(CancellationToken::new(), limits),
                    );
                    if limit == used {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        assert!(result.unwrap_err().contains("FXCT0002"));
                    }
                }
                let token = CancellationToken::new();
                token.cancel();
                assert!(
                    execute(
                        &compiled,
                        &input,
                        "cancel",
                        &mut InvocationControl::new(token, WorkLimits::unbounded())
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                for excluded in [
                    "node()[1]",
                    "processing-instruction('pi')",
                    "//comment()[1]",
                    "r/node()",
                    "@*[1]",
                    "namespace::*[1]",
                    "$t",
                ] {
                    let refused =
                        xml.replace("select=\"node()\"", &format!("select=\"{excluded}\""));
                    let error = selected(&[(PRINCIPAL, &refused)]).unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported, "{excluded}");
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

fn child_kind_iteration_input() -> Document {
    Document::from_parsed(
        parse_document(
            "urn:iteration-kinds",
            b"<!--a--><?top b?><r>t<!--c--><?pi d?><e/></r><!--z-->",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}
