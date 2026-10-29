//! Source sum conversion, selected admission and resource controls.
use super::*;

#[test]
fn b17_source_sum_whitespace_preflight() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b17:sum-source",
            b"<r><normal a=' &#x9;2&#xA; '> &#x9;2&#xA; </normal><nbsp a='&#xA0;2&#xA0;'>&#xA0;2&#xA0;</nbsp><em a='&#x2003;2&#x2003;'>&#x2003;2&#x2003;</em></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let mut mismatches = Vec::new();
    for (expression, expected) in [
        ("sum(r/normal)", "2"),
        ("sum(r/missing)", "0"),
        ("sum(r/nbsp)", "NaN"),
        ("sum(r/em)", "NaN"),
        ("sum(r/normal/@a)", "2"),
        ("sum(r/nbsp/@a)", "NaN"),
        ("sum(r/em/@a)", "NaN"),
    ] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
        );
        let style = Document::from_parsed(
            parse_document(
                "urn:b17:sum-style",
                xml.as_bytes(),
                super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        let compiled =
            crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap();
        let actual = execute(
            &compiled,
            &input,
            "sum-whitespace",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        sum_controls(&compiled, &input, expected);
        for version in ["1.0", "2.0", "3.0"] {
            let selected = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &selected,
                    &input,
                    "selected-sum",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        if actual != expected {
            mismatches.push((expression, actual, expected));
        }
    }
    assert!(
        mismatches.is_empty(),
        "incorrect numeric-string whitespace: {mismatches:?}"
    );
}

#[test]
fn selected_b17_source_sum_scope() {
    let input = Document::from_parsed(parse_document("urn:sum-source", b"<r><n a='2'>1.5</n><n a='-1'> -0.5 </n><bad>word</bad><blank> </blank><exp>1e2</exp></r>", super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("sum(r/n)", "1"),
            ("sum(r/n/@a)", "1"),
            ("sum(r/missing)", "0"),
            ("sum(r/bad)", "NaN"),
            ("sum(r/blank)", "NaN"),
            ("sum(r/exp)", "NaN"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "sum",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        for expression in [
            "sum($nodes)",
            "sum(r/*)",
            "sum(/r/n)",
            "sum(r/n[1])",
            "sum(r/n/@*)",
            "sum(r/p:n)",
            "sum(r/n)+1",
            "sum()",
        ] {
            assert!(
                program(version, expression).is_err(),
                "{version}: {expression}"
            );
        }
    }
    controls("sum(r/group/a)");
}

fn sum_controls(compiled: &StylesheetProgram, input: &Document, expected: &str) {
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(compiled, input, "measure", &mut measured).unwrap(),
        expected
    );
    for domain in [WorkDomain::XPathNodeVisit, WorkDomain::ResultNode] {
        let used = measured.consumed(domain);
        assert!(used > 0);
        for limit in [used - 1, used] {
            let mut limits = WorkLimits::unbounded();
            match domain {
                WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                WorkDomain::ResultNode => limits.result_nodes = limit,
                _ => unreachable!(),
            }
            let result = execute(
                compiled,
                input,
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
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 0);
    assert!(
        execute(compiled, input, "cancel", &mut cancelled)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            compiled,
            input,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}
