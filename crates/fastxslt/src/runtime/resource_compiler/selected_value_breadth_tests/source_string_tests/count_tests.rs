//! Bounded source count admission through the existing shared path evaluator.
use super::*;

fn count_program(
    version: &str,
    strip: &str,
    expression: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    selected(&[(
        PRINCIPAL,
        &format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        ),
    )])
}

#[test]
fn selected_b26_named_child_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <div/><p:div/><div><div/></div><a-b/><empty/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expr, expected) in [
                ("count(div)", "2"),
                ("count( a-b )", "1"),
                ("count(missing)", "0"),
                ("count(r)", "0"),
            ] {
                let compiled = count_program(version, strip, expr).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
            }
            for expr in [
                "count(r/div)",
                "count(//div/b)",
                "count(/r)",
                "count(p:div)",
                "count(div[1])",
                "count($v)",
                "count(@v)",
                "count(div)+1",
            ] {
                assert_eq!(
                    count_program(version, strip, expr).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
        let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="count(r)"/><xsl:for-each select="r/div"><xsl:value-of select="count(div)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &source,
                "changing-count-focus",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "101"
        );
    }
}

#[test]
fn selected_b26_terminal_text_comment_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><a>one<b/>two<!--c--><?pi x?></a><a> </a><p:a>hidden<!--p--></p:a><group><a>A<!--g-->B</a></group></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expr, expected) in [
                ("count(a/text())", if strip.is_empty() { "3" } else { "2" }),
                ("count(a/comment())", "1"),
                ("count(group/a/text())", "2"),
                ("count(group/a/comment())", "1"),
                ("count(missing/text())", "0"),
                ("count(missing/comment())", "0"),
            ] {
                let compiled = count_program(version, strip, expr).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                // Counting nodes must not need their string values.
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes: 0,
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "count-without-atomization",
                        &mut control
                    )
                    .unwrap(),
                    expected
                );
                assert_eq!(control.consumed(WorkDomain::XdmStringValueNode), 0);
            }
            for expr in [
                "count(/r/a/text())",
                "count(//a/text())",
                "count(a/*/text())",
                "count(p:a/text())",
                "count(a[1]/text())",
                "count(a/text()[1])",
                "count($v/text())",
                "count(a/processing-instruction())",
                "count(a/node())",
                "count(a/text())+1",
            ] {
                assert_eq!(
                    count_program(version, strip, expr).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}

#[test]
fn selected_b26_root_descendant_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <a/><p:a/><nest><a/><empty/></nest></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expr, expected) in [
                ("count(//*)", "6"),
                ("count(//a)", "2"),
                ("count(//r)", "1"),
                ("count(//missing)", "0"),
            ] {
                for context in ["r", "r/nest"] {
                    let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{context}"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
                    super::super::source_arithmetic::measured_controls(
                        &compiled,
                        &source,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                    let mut control = InvocationControl::new(
                        CancellationToken::new(),
                        WorkLimits {
                            xdm_string_value_nodes: 0,
                            ..WorkLimits::unbounded()
                        },
                    );
                    assert_eq!(
                        execute(&compiled, &source, "root-count", &mut control).unwrap(),
                        expected
                    );
                }
            }
            for expr in [
                "count(//p:a)",
                "count(//a[1])",
                "count(//a/b)",
                "count(//text())",
                "count(//comment())",
                "count(.//a)",
                "count(/descendant::*)",
                "count(//*)+1",
            ] {
                assert_eq!(
                    count_program(version, strip, expr).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}

#[test]
fn selected_b26_attribute_presence_count() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><a x=''/><a x='0'/><a/><a p:x='wrong'/><p:a x='wrong'/><g><a x='nested'/></g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("count(a[@x])", "2"),
                ("count( a[@x] )", "2"),
                ("count(a[@missing])", "0"),
                ("count(missing[@x])", "0"),
            ] {
                let compiled = count_program(version, strip, expression).unwrap();
                super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                let mut control = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes: 0,
                        ..WorkLimits::unbounded()
                    },
                );
                assert_eq!(
                    execute(&compiled, &source, "count-no-atomization", &mut control).unwrap(),
                    expected
                );
                assert_eq!(control.consumed(WorkDomain::XdmStringValueNode), 0);
            }
            for expression in [
                "count(a[@x=''])",
                "count(a[not(@x)])",
                "count(a[@x and @y])",
                "count(a[@p:x])",
                "count(p:a[@x])",
                "count(*[@x])",
                "count(a[@*])",
                "count(a/b[@x])",
                "count(a[@x])+1",
            ] {
                assert_eq!(
                    count_program(version, strip, expression)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{expression}"
                );
            }
        }
    }
}
