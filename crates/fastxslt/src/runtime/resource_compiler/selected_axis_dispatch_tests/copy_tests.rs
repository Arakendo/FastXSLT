//! Bounded selected shallow-copy integration and shared controls.
use super::composition::{controls, input};
use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

#[test]
fn selected_b32_empty_copy() {
    let source = input("<r a='A'><n x='X'><deep/></n>text<!--comment--><?pi data?></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy/><xsl:for-each select="r/@a"><xsl:copy/></xsl:for-each><xsl:for-each select="r"><xsl:apply-templates select="node()" mode="v"/></xsl:for-each><xsl:text>tail</xsl:text><xsl:for-each select="r/@a"><xsl:copy/></xsl:for-each></out><xsl:for-each select="r/@a"><xsl:copy/></xsl:for-each></xsl:template><xsl:template match="node()" mode="v"><xsl:copy/></xsl:template></xsl:stylesheet>"#
        );
        let expected = "<out a=\"A\"><n></n>text<!--comment--><?pi data?>tail</out>";
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, expected);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(
            execute(&compiled, &source, "measure", &mut measured).unwrap(),
            expected
        );
        for domain in [WorkDomain::ResultNode, WorkDomain::ResultTextByte] {
            let used = measured.consumed(domain);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::ResultNode => limits.result_nodes = limit,
                    WorkDomain::ResultTextByte => limits.result_text_bytes = limit,
                    _ => unreachable!(),
                }
                let result = execute(
                    &compiled,
                    &source,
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
        assert!(
            execute(
                &compiled,
                &source,
                "active",
                &mut InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultNode, 1)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        controls(&compiled, &source, expected);
        for excluded in [
            r#"<xsl:copy use-attribute-sets="a"/>"#,
            r#"<xsl:copy><xsl:attribute name="a">x</xsl:attribute></xsl:copy>"#,
            r#"<xsl:copy copy-namespaces="no"/>"#,
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("<xsl:copy/>", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b32_copy_body() {
    let source = input("<r a='A'><n xmlns:p='urn:p' p:b='B'>text<!--c--><?pi data?></n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:copy><out><xsl:apply-templates/></out></xsl:copy></xsl:template><xsl:template match="@*|node()"><xsl:copy><xsl:apply-templates select="@*|node()"/></xsl:copy></xsl:template></xsl:stylesheet>"#
        );
        let expected =
            "<out><r a=\"A\"><n xmlns:p=\"urn:p\" p:b=\"B\">text<!--c--><?pi data?></n></r></out>";
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, expected);
        assert!(
            execute(
                &compiled,
                &source,
                "active",
                &mut InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultNode, 2)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        controls(&compiled, &source, expected);
        let kinds = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="r/n"><xsl:for-each select="node()"><xsl:copy><xsl:text>ignored</xsl:text></xsl:copy></xsl:for-each></xsl:for-each><xsl:for-each select="r"><xsl:copy><xsl:if test="true()">selected</xsl:if></xsl:copy></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &kinds)]).unwrap(),
            &source,
            "<out>text<!--c--><?pi data?><r>selected</r></out>",
        );
        let rejected = style.replace(
            "<xsl:copy>",
            "<xsl:copy><xsl:attribute name=\"bad\">no</xsl:attribute>",
        );
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
#[test]
fn copied_source_attribute_charges_utf8_before_retention() {
    let source = input("<r a='é水'/>");
    for (body, expected) in [
        (
            r#"<out><xsl:for-each select="r/@a"><xsl:copy/></xsl:for-each></out>"#,
            "<out a=\"é水\"></out>",
        ),
        (r#"<xsl:copy-of select="r"/>"#, "<r a=\"é水\"></r>"),
    ] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        for limit in [0, 4, 5] {
            let mut limits = WorkLimits::unbounded();
            limits.result_text_bytes = limit;
            let mut control = InvocationControl::new(CancellationToken::new(), limits);
            let result = execute(&program, &source, "attribute", &mut control);
            if limit == 5 {
                assert_eq!(result.unwrap(), expected);
                assert_eq!(control.consumed(WorkDomain::ResultTextByte), 5);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 0);
        assert!(
            execute(&program, &source, "cancel", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &program,
                &source,
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}
