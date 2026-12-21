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

#[test]
fn selected_b35_exact_sibling_position_uses_source_order() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(parse_document("urn:b35:position",
        br#"<r xmlns:p="urn:p"><g><?a x?><a z="2">A</a><p:a/><b/><a z="1">B</a></g><g><a z="3">C</a></g></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let compile = |pattern: &str| {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
            <xsl:output method="text"/>
            <xsl:template match="/"><xsl:apply-templates select="r/g"/></xsl:template>
            <xsl:template match="g"><xsl:apply-templates select="a"><xsl:sort select="@z" data-type="number"/></xsl:apply-templates></xsl:template>
            <xsl:template match="a[position()=1]">1<xsl:value-of select="."/></xsl:template>
            <xsl:template match="{pattern}">2<xsl:value-of select="."/></xsl:template>
            </xsl:stylesheet>"#
            );
            selected(&[(PRINCIPAL, &sheet)])
        };
        let program = compile("a[position() = 2]").unwrap();
        let run =
            |control: &mut InvocationControl| execute(&program, &source, "positions", control);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(run(&mut measured).unwrap(), "2B1A1C");
        let used = measured.consumed(WorkDomain::XsltTemplateCandidate);
        let mut limits = WorkLimits::unbounded();
        limits.xslt_template_candidates = used - 1;
        assert!(
            run(&mut InvocationControl::new(
                CancellationToken::new(),
                limits
            ))
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert!(
            run(&mut InvocationControl::unbounded().cancelling_after_template_candidates(1))
                .unwrap_err()
                .contains("FXCT0001")
        );
        let mut exact = WorkLimits::unbounded();
        exact.xslt_template_candidates = used;
        assert_eq!(
            run(&mut InvocationControl::new(CancellationToken::new(), exact)).unwrap(),
            "2B1A1C"
        );
        for pattern in [
            "a[position()=+2]",
            "a[position()&lt;+2]",
            "a[position()=2]|b",
        ] {
            let error = compile(pattern).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{pattern}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b35_last_named_sibling_under_builtin_descent() {
    let source = Document::from_parsed(parse_document("urn:b35:last",
        br#"<r xmlns:p="urn:p"><g><a>A</a><a>B</a><?a x?><p:a>D</p:a><b/></g><g><a>C</a><!--tail--></g></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let compile = |pattern: &str| compile_text_pattern(version, pattern);
        let program = compile("a[position()=last()]").unwrap();
        check_pattern_controls(&program, &source, "BC", 12);
        for pattern in ["a[position()&lt;last()]", "a[position()=last()]|b"] {
            let error = compile(pattern).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{pattern}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

fn check_pattern_controls(
    program: &StylesheetProgram,
    source: &Document,
    expected: &str,
    minimum_visits: usize,
) {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let run = |control: &mut InvocationControl| execute(program, source, "sibling", control);
    let mut measured = InvocationControl::unbounded();
    assert_eq!(run(&mut measured).unwrap(), expected);
    let used = measured.consumed(WorkDomain::XPathNodeVisit);
    assert!(used >= minimum_visits);
    let limited = |budget| {
        let mut limits = WorkLimits::unbounded();
        limits.xpath_node_visits = budget;
        run(&mut InvocationControl::new(
            CancellationToken::new(),
            limits,
        ))
    };
    assert!(limited(used - 1).unwrap_err().contains("FXCT0002"));
    assert!(
        run(&mut InvocationControl::unbounded().cancelling_after_template_candidates(1))
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(limited(used).unwrap(), expected);
}

#[test]
fn selected_b35_sibling_attribute_predicate_order() {
    let source = Document::from_parsed(parse_document("urn:b35:attribute-order",
        br#"<r xmlns:p="urn:p"><g><?a n?><a p:k="x">A</a><b/><a k="x">B</a><p:a k="x"/><a k="x">C</a></g><g><a k="x">D</a><a>E</a><a k="x">F</a></g></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let compile = |pattern: &str| compile_text_pattern(version, pattern);
        for (pattern, expected) in [
            ("a[2][@k='x']", "B"),
            ("a[position()=2 and @k='x']", "B"),
            ("a[@k='x'][2]", "CF"),
        ] {
            let program = compile(pattern).unwrap();
            check_pattern_controls(&program, &source, expected, 1);
        }
        for pattern in ["a[2 and @k='x']", "a[+2][@k='x']", "a[2][@k='x']|b"] {
            let error = compile(pattern).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{pattern}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

fn compile_text_pattern(
    version: &str,
    pattern: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    let sheet = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
            <xsl:output method="text"/>
            <xsl:template match="{pattern}"><xsl:value-of select="."/></xsl:template>
            <xsl:template match="text()"/>
            </xsl:stylesheet>"#
    );
    selected(&[(PRINCIPAL, &sheet)])
}

#[test]
fn selected_b35_paired_attribute_equality() {
    let source = Document::from_parsed(parse_document("urn:b35:pair",
        br#"<r xmlns:p="urn:p"><a y="2" x="1">A</a><a x="1" y="2">B</a><a x="1">C</a><a y="2">D</a><a p:x="1" y="2">E</a><a x="1" y="3">F</a><p:a x="1" y="2">G</p:a></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (pattern, expected) in [
            ("a[@x='1'][@y='2']", "AB"),
            ("a[@x='1' and @y='2']", "AB"),
            ("a[@x='1' and @x='1']", "ABCF"),
            ("a[@x='1'][@x='2']", ""),
        ] {
            let program = compile_text_pattern(version, pattern).unwrap();
            check_pattern_controls(&program, &source, expected, 10);
        }
        for pattern in ["a[@x='1'][@y='2']|b", "a[@x='1' and @y='2']|a"] {
            let error = compile_text_pattern(version, pattern).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{pattern}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b35_two_same_name_predicate_arms_dispatch_once() {
    let source = Document::from_parsed(parse_document("urn:b35:pair-union",
        br#"<r><g><a x="1" y="2">A</a><a x="1" y="3">B</a><a>C</a></g><g><a x="1" y="2">D</a></g></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (left, right, expected) in [
            ("a[position()=1]", "a[position()=last()]", "ACD"),
            ("a[@x='1'][@y='2']", "a[@x='1'][@y='3']", "ABD"),
            ("a[@x='1'][@y='2']", "a[@y='2' and @x='1']", "AD"),
        ] {
            for pattern in [format!("{left} | {right}"), format!("{right}|{left}")] {
                let program = compile_text_pattern(version, &pattern).unwrap();
                check_pattern_controls(&program, &source, expected, 1);
            }
        }
        for pattern in [
            "a|a[position()=1]",
            "a[position()=last()]|b[position()=1]",
            "a[@x='1'][@y='2']|a[position()=1]",
            "a[1][@x='1']|a[2][@x='1']",
            "a[position()&lt;last()]|a[position()=4]",
            "a[position()=1]|a[position()=2]|a[position()=3]",
        ] {
            let error = compile_text_pattern(version, pattern).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{pattern}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b35_strict_sibling_upper_bound() {
    let source = Document::from_parsed(parse_document("urn:b35:before",
        br#"<r xmlns:p="urn:p"><g><?a x?><p:a>P</p:a><a>A</a><a>B</a><b/><a>C</a><a>D</a></g><g><a>E</a></g></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (pattern, expected) in [
            ("a[position()&lt;1]", ""),
            ("a[position()&lt;2]", "AE"),
            ("a[position() &lt; 3]", "ABE"),
            ("a[position()&lt;2]|a[position()=4]", "ADE"),
            ("a[position()=1] | a[position()&lt;3]", "ABE"),
        ] {
            let program = compile_text_pattern(version, pattern).unwrap();
            check_pattern_controls(&program, &source, expected, 1);
        }
    }
}

#[test]
fn selected_b35_named_element_string_match() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source=Document::from_parsed(parse_document("urn:b35:string",
        br#"<r xmlns:p="urn:p"><a>X<n>Y</n><!--ignored--></a><a>Z</a><p:a>XY</p:a><a>Q</a></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (pattern, expected) in [
            ("a[.='XY']", "XY"),
            ("a[.='XY' or .='Q']", "XYQ"),
            ("a[not(.='XY')]", "ZQ"),
            ("a[.!='XY']", "ZQ"),
        ] {
            let program = compile_text_pattern(version, pattern).unwrap();
            let run =
                |control: &mut InvocationControl| execute(&program, &source, "string", control);
            let mut measured = InvocationControl::unbounded();
            assert_eq!(run(&mut measured).unwrap(), expected);
            let used = measured.consumed(WorkDomain::XdmStringValueNode);
            assert!(used >= 9);
            let limited = |budget| {
                let mut limits = WorkLimits::unbounded();
                limits.xdm_string_value_nodes = budget;
                run(&mut InvocationControl::new(
                    CancellationToken::new(),
                    limits,
                ))
            };
            assert!(limited(used - 1).unwrap_err().contains("FXCT0002"));
            assert!(
                run(&mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XdmStringValueNode, 2))
                .unwrap_err()
                .contains("FXCT0001")
            );
            assert_eq!(limited(used).unwrap(), expected);
        }
        for pattern in ["a[contains(.,'X')]", "a[.='Q']|a[.='Z']"] {
            let error = compile_text_pattern(version, pattern).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{pattern}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b35_sequential_position_focus() {
    let source=Document::from_parsed(parse_document("urn:b35:chain",
        br#"<r xmlns:p="urn:p"><g><?a skip?><a>A</a><a>B</a><p:a>P</p:a><a>C</a><a>D</a><a>E</a></g><g><a>F</a><a>G</a><a>H</a></g></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (pattern, expected) in [
            ("a[(position() mod 2)=1][position() &gt; 1]", "CEH"),
            (
                "a[(position() mod 2)=1][position() &gt; 1][position()=2]",
                "E",
            ),
            ("a[(position() mod 2) &gt; 0][position() &gt; 1][2]", "E"),
            ("a[(position() mod 2)=1][position() &gt; 1][last()]", "EH"),
        ] {
            check_pattern_controls(
                &compile_text_pattern(version, pattern).unwrap(),
                &source,
                expected,
                1,
            );
        }
        for pattern in [
            "a[(position() mod 0)=1][1]",
            "a[(position() mod 2)=1][+1]",
            "a[(position() mod 2)=1][1]|b",
            "a[(position() mod 2)=1][@k=1]",
            "a[(position() mod 2)=1][1][2][3]",
        ] {
            assert_eq!(
                compile_text_pattern(version, pattern).unwrap_err().category,
                FailureCategory::Unsupported,
                "{pattern}"
            );
        }
    }
}

#[test]
fn selected_b35_sequential_attribute_focus() {
    let source=Document::from_parsed(parse_document("urn:b35:sequence-attributes",
        br#"<r xmlns:p="urn:p"><a k="2">A</a><a k="5">B</a><a k=" 8 ">C</a><a/><a k="&#160;11">D</a><a/><a p:k="14">E</a></r>"#,
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (pattern, expected) in [
            ("a[(position() mod 2)=1][@k &gt; 5][last()]", "C"),
            ("a[(@k mod 3)=2][position() &gt; 1][last()]", "C"),
            ("a[(position() mod 2)=1][2][@k &lt; 10]", "C"),
            ("a[(position() mod 2)=1][2][@k &lt; 8]", ""),
        ] {
            check_pattern_controls(
                &compile_text_pattern(version, pattern).unwrap(),
                &source,
                expected,
                1,
            );
        }
        for pattern in [
            "a[(@k mod 0)=1][2][last()]",
            "a[(@k mod 3)=1][@k=1][last()]",
            "a[(position() mod 2)=1][@k=1][last()]|b",
        ] {
            assert_eq!(
                compile_text_pattern(version, pattern).unwrap_err().category,
                FailureCategory::Unsupported,
                "{pattern}"
            );
        }
    }
}

#[test]
fn selected_b36_key_pattern_is_relative_to_indexed_nodes() {
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let compile = |pattern: &str| {
        let sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
            <xsl:output method="text"/>
            <xsl:key name="k" match="g" use="@key"/>
            <xsl:template match="{pattern}"><xsl:value-of select="."/></xsl:template>
            <xsl:template match="text()"/>
        </xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &sheet)])
    };
    let input = |value: &str| {
        Document::from_parsed(
            parse_document(
                "urn:b36:key",
                value.as_bytes(),
                super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap()
    };
    let source = input(
        "<r xmlns:p='urn:p'><v>X</v><g key='a/b'><v>A</v><p:v>wrong</p:v><g key='a/b'><v>B</v></g></g><g key='z'><v>C</v></g></r>",
    );
    let other = input("<r><g key='z'><v>X</v></g><g key='a/b'><v>Y</v></g></r>");
    let program = compile("key('k','a/b')//v").unwrap();
    check_pattern_controls(&program, &source, "AB", 1);
    for (doc, expected) in [(&other, "Y"), (&source, "AB")] {
        assert_eq!(
            execute(&program, doc, "reuse", &mut InvocationControl::unbounded()).unwrap(),
            expected
        );
    }
    let scoped = input(
        "<r xmlns:p='urn:p'><g key='a/b'><v>A</v><p:v>B</p:v><w><v>C</v></w></g><g key='z'><v>D</v></g></r>",
    );
    for (pattern, expected) in [("key('k','a/b')", "ABC"), ("key('k','a/b')/v", "A")] {
        let program = compile(pattern).unwrap();
        check_pattern_controls(&program, &scoped, expected, 1);
        assert_eq!(
            execute(
                &program,
                &other,
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "Y"
        );
    }
    for pattern in [
        "key('k','x')/v/w",
        "key('k','x')|v",
        "key('k','x')/v|v",
        "key('k','x')//v|v",
        "key('k','x')//*",
    ] {
        assert_eq!(
            compile(pattern).unwrap_err().category,
            FailureCategory::Unsupported,
            "{pattern}"
        );
    }
}

#[test]
fn b36_element_union_excludes_same_named_attributes() {
    for pattern in ["A | B", "r/A | r/B"] {
        element_pattern_kind_controls(pattern, r#"<r A="attr" B="other"><A/><B/></r>"#, "aaEE");
    }
}

#[test]
fn b36_element_local_excludes_same_named_attributes() {
    element_pattern_kind_controls(
        "*:A",
        r#"<r xmlns:p="urn:p" p:A="attr" A="other"><A/><p:A/></r>"#,
        "aaEE",
    );
}

#[test]
fn b36_element_namespace_excludes_same_named_attributes() {
    element_pattern_kind_controls(
        "p:*",
        r#"<r xmlns:p="urn:p" p:A="attr" p:B="other"><p:A/><p:B/></r>"#,
        "aaEE",
    );
}

fn element_pattern_kind_controls(pattern: &str, input: &str, expected: &str) {
    let parse = |uri: &str, xml: &str| {
        Document::from_parsed(
            parse_document(uri, xml.as_bytes(), super::super::super::XML_LIMITS).unwrap(),
        )
        .unwrap()
    };
    let source = parse("urn:b36:union", input);
    let sheet = parse(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="3.0">
            <xsl:output method="text"/>
            <xsl:template match="r"><xsl:apply-templates select="@*"/><xsl:apply-templates select="*"/></xsl:template>
            <xsl:template match="{pattern}">E</xsl:template>
            <xsl:template match="@*">a</xsl:template>
        </xsl:stylesheet>"#
        ),
    );
    let program = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&sheet).unwrap();
    check_pattern_controls(&program, &source, expected, 1);
}

#[test]
fn key_descendant_prefix_match_respects_index_scope_and_sibling_order() {
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let pattern = "key('k','a/b')//v[n[starts-with(@s,'J')]]";
    let sheet = format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:key name="k" match="g | h" use="@id"/>
        <xsl:template match="/"><xsl:apply-templates select="//v"/></xsl:template>
        <xsl:template match="{pattern}"><xsl:value-of select="@id"/></xsl:template>
        <xsl:template match="*">-</xsl:template>
    </xsl:stylesheet>"#
    );
    let input = |xml: &str| {
        Document::from_parsed(
            parse_document(
                "urn:key-prefix",
                xml.as_bytes(),
                super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap()
    };
    let source = input(
        "<r xmlns:p='urn:p'><v id='X'><n s='J'/></v><g id='a/b'><v id='A'><n s='x'/><n s='Joe'/></v><v id='B'><n p:s='J'/><p:n s='J'/></v><h id='a/b'><v id='C'><n s='J'/></v></h></g><h id='a/b'><v id='D'><n s='Jess'/></v></h></r>",
    );
    let other = input("<r><g id='other'><v id='X'><n s='Jo'/></v></g></r>");
    let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
    let ordinary =
        crate::compile::golden_stylesheet_experiment::compile_stylesheet(&input(&sheet)).unwrap();
    for program in [&ordinary, &compiled] {
        check_pattern_controls(program, &source, "-A-CD", 1);
        for (doc, expected) in [(&other, "-"), (&source, "-A-CD")] {
            for mut control in [
                InvocationControl::unbounded(),
                InvocationControl::unbounded().without_key_index_cache(),
            ] {
                assert_eq!(
                    execute(program, doc, "prefix", &mut control).unwrap(),
                    expected
                );
            }
        }
    }
    for bad in [
        sheet.replace("//v[n", "/v[n"),
        sheet.replace("//v[n", "//v/v[n"),
        sheet.replace("//v[n", "//*[n"),
        sheet.replace("//v[n", "//v[語"),
        sheet.replace("1.0", "2.0"),
        sheet.replace(pattern, &format!("{pattern}|v")),
        sheet.replace(pattern, &format!(r#"{pattern}" mode="m"#)),
        sheet.replace(pattern, &format!(r#"{pattern}" priority="1"#)),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn key_descendant_pair_requires_direct_child_and_one_dispatch_per_hit() {
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let pattern = "key('k','a/b')//box/v";
    let sheet = format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:key name="k" match="g" use="@id"/>
        <xsl:template match="/"><xsl:apply-templates select="//v"/></xsl:template>
        <xsl:template match="{pattern}"><xsl:value-of select="@id"/></xsl:template>
        <xsl:template match="*">-</xsl:template>
    </xsl:stylesheet>"#
    );
    let input = |xml: &str| {
        Document::from_parsed(
            parse_document(
                "urn:key-pair",
                xml.as_bytes(),
                super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap()
    };
    let source = input(
        "<r xmlns:p='urn:p'><g id='a/b'><box><v id='A'/><x><v id='B'/></x></box><p:box><v id='C'/></p:box><g id='a/b'><x><box><v id='D'/></box></x></g></g><g id='z'><box><v id='E'/></box></g></r>",
    );
    for program in [
        selected(&[(PRINCIPAL, &sheet)]).unwrap(),
        crate::compile::golden_stylesheet_experiment::compile_stylesheet(&input(&sheet)).unwrap(),
    ] {
        check_pattern_controls(&program, &source, "A--D-", 1);
        let mut uncached = InvocationControl::unbounded().without_key_index_cache();
        assert_eq!(
            execute(&program, &source, "pair", &mut uncached).unwrap(),
            "A--D-"
        );
    }
    for bad in [
        sheet.replace("//box/v", "/box/v"),
        sheet.replace("//box/v", "//box//v"),
        sheet.replace("//box/v", "//box/v/w"),
        sheet.replace("//box/v", "//box/v[1]"),
        sheet.replace("//box/v", "//box/*"),
        sheet.replace("//box/v", "//語/v"),
        sheet.replace("1.0", "2.0"),
        sheet.replace(pattern, &format!("{pattern}|v")),
        sheet.replace(pattern, &format!(r#"{pattern}" mode="m"#)),
        sheet.replace(pattern, &format!(r#"{pattern}" priority="1"#)),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{bad}"
        );
    }
}

#[test]
fn keyed_descendant_pair_filters_each_candidate_in_its_own_context() {
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let pattern = "key('k','z')//box/v[n/@s='Q'][t='xy']";
    let sheet = format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:key name="k" match="g | h" use="@id"/>
        <xsl:template match="/"><xsl:apply-templates select="//v"/></xsl:template>
        <xsl:template match="{pattern}"><xsl:value-of select="@id"/></xsl:template>
        <xsl:template match="*">-</xsl:template>
    </xsl:stylesheet>"#
    );
    let input = |xml: &str| {
        Document::from_parsed(
            parse_document(
                "urn:key-filters",
                xml.as_bytes(),
                super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap()
    };
    let source = input(
        "<r xmlns:p='urn:p'><g id='z'><h id='z'><box><v id='A'><n/><n s='Q'/><t>x<i>y</i></t></v><v><n p:s='Q'/><t>xy</t></v><v><n s='Q'/></v><v id='B'><n s='Q'/><t>no</t><t>xy</t></v></box></h></g></r>",
    );
    let other = input("<r><g id='other'><box><v id='C'><n s='Q'/><t>xy</t></v></box></g></r>");
    for program in [
        selected(&[(PRINCIPAL, &sheet)]).unwrap(),
        crate::compile::golden_stylesheet_experiment::compile_stylesheet(&input(&sheet)).unwrap(),
    ] {
        check_pattern_controls(&program, &source, "A--B", 1);
        for (doc, expected) in [(&other, "-"), (&source, "A--B")] {
            for mut control in [
                InvocationControl::unbounded(),
                InvocationControl::unbounded().without_key_index_cache(),
            ] {
                assert_eq!(
                    execute(&program, doc, "filters", &mut control).unwrap(),
                    expected
                );
            }
        }
    }
    for predicates in [
        "[t='xy'][n/@s='Q']",
        "[n/@s!='Q'][t='xy']",
        "[n/@s='Q'][t!='xy']",
        "[n/@s='Q'][t='xy'][1]",
        "[n/@s='Q'][t/u='xy']",
        "[n/m/@s='Q'][t='xy']",
    ] {
        let bad = sheet.replace("[n/@s='Q'][t='xy']", predicates);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{predicates}"
        );
    }
}
