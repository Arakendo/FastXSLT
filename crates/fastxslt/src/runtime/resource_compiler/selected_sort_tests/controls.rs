use super::*;
use crate::runtime::golden_runtime_experiment::execute_program;

const KIND: &str = "data-type='{$v}'";
const ORDER: &str = "data-type='number' order='{$v}'";
const CASE: &str = "lang='en-US' case-order='{$v}'";

fn style(attributes: &str, value: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/><xsl:template match="doc"><xsl:variable name="v" select="'{value}'"/>
    <xsl:for-each select="t"><xsl:sort {attributes}/><xsl:value-of select="@id"/></xsl:for-each>
    </xsl:template></xsl:stylesheet>"#
    )
}

fn input(values: &str) -> Document {
    Document::from_parsed(
        parse_document(
            "urn:controls",
            values.as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn selected_sort_control_reads_a_single_bound_variable() {
    let numbers = input("<doc><t id='a'>10</t><t id='b'>2</t><t id='c'>2</t></doc>");
    let letters = input("<doc><t id='a'>A</t><t id='b'>a</t><t id='c'>a</t></doc>");
    for (attr, value, source, expected) in [
        (KIND, "number", &numbers, "bca"),
        (KIND, "text", &numbers, "abc"),
        (ORDER, "descending", &numbers, "abc"),
        (ORDER, "ascending", &numbers, "bca"),
        (CASE, "upper-first", &letters, "abc"),
        (CASE, "lower-first", &letters, "bca"),
    ] {
        let xml = style(attr, value);
        assert_eq!(
            execute(
                &compiler_program(&xml, false),
                source,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        sort_controls(&compiler_program(&xml, true), source, expected);
    }
}

#[test]
fn selected_sort_control_rejects_bad_values_at_execution() {
    let doc = input("<doc><t>1</t><t>2</t></doc>");
    for (attr, code, category) in [
        (KIND, "FXST1044", FailureCategory::Unsupported),
        (ORDER, "XTDE0030", FailureCategory::Invalid),
        (CASE, "XTDE0030", FailureCategory::Invalid),
    ] {
        let program = compiler_program(&style(attr, "invalid"), true);
        for _ in 0..2 {
            let err = execute_program(&program, &doc, "bad", &mut InvocationControl::unbounded())
                .unwrap_err();
            assert_eq!(err.code, code);
            assert_eq!(err.category, category);
            assert_eq!(err.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_sort_control_keeps_scope_and_shape_guards() {
    for xml in [
        style("data-type='{$unknown}'", "text"),
        style("data-type='{$v}' order='{$v}'", "text"),
        style("data-type='{$v}' select='.'", "text"),
        style("lang='{$v}'", "en"),
        style(KIND, "text").replace("1.0", "2.0"),
        style(KIND, "text").replace("<xsl:sort ", "<xsl:sort/><xsl:sort "),
        style(KIND, "text").replace("<xsl:value-of", "<xsl:sort/><xsl:value-of"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{xml}"
        );
    }
}
