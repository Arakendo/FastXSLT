use super::*;

fn sheet(binding: &str, key: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="/">
        <xsl:variable name="column" select="{binding}"/>
        <xsl:for-each select="doc/row">
            <xsl:sort select="{key}" data-type="text"/>
            <xsl:value-of select="@id"/>
        </xsl:for-each>
    </xsl:template></xsl:stylesheet>"#
    )
}

fn input() -> Document {
    Document::from_parsed(
        parse_document(
            "urn:cols",
            br#"<doc xmlns:p="urn:p">
    <columns><name>missing</name><name>left</name></columns>
    <row id="A"><p:left>a</p:left><left>z</left><left>a</left></row>
    <row id="B"><p:left>z</p:left><left>b</left></row>
    <row id="C"><p:left>b</p:left></row></doc>"#,
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

const KEY: &str = "./*[name(.) = $column]";

#[test]
fn child_name_sort_preserves_comparison_types() {
    let source = input();
    for (binding, expected) in [
        ("doc/columns/name", "CBA"),
        ("doc/columns/none", "ABC"),
        ("contains('yes','y')", "ACB"),
        ("contains('yes','x')", "ABC"),
        ("'left'", "CBA"),
        ("'p:left'", "ACB"),
        ("1", "ABC"),
    ] {
        let program = compiler_program(&sheet(binding, KEY), false);
        sort_controls(&program, &source, expected);
    }
}

#[test]
fn selected_child_name_sort_checks_visible_variables() {
    let source = input();
    for (binding, expected) in [
        ("'left'", "CBA"),
        ("'p:left'", "ACB"),
        ("contains('y','y')", "ACB"),
        ("1", "ABC"),
    ] {
        for key in [KEY, "*[$column=name(.)]"] {
            let style = sheet(binding, key);
            sort_controls(&compiler_program(&style, true), &source, expected);
        }
    }
    let style = sheet("'left'", KEY);
    let global = style
        .replace(r#"<xsl:template match="/">"#, "")
        .replace("<xsl:for-each", r#"<xsl:template match="/"><xsl:for-each"#);
    sort_controls(&compiler_program(&global, true), &source, "CBA");
    for excluded in [
        style.replace("1.0", "2.0"),
        style.replace("$column", "$unknown"),
        style.replace("doc/row", "row"),
        style.replace(KEY, "*[name(.)=$column][1]"),
        style.replace(KEY, "*[name(.)&#xA0;=$column]"),
        style.replace("data-type=\"text\"", "data-type=\"number\""),
        style.replace("<xsl:sort ", "<xsl:sort/><xsl:sort "),
        style.replace(KEY, &format!("{KEY}{}", " ".repeat(4097 - KEY.len()))),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn selected_child_name_sort_literal_matches_first_or_preserves_ties() {
    let source = input();
    let literal_sheet = |key: &str| {
        sheet("'unused'", key).replace(r#"<xsl:variable name="column" select="'unused'"/>"#, "")
    };
    for (key, expected) in [
        ("./*[name(.) = 'never']", "ABC"),
        ("./*[name(.) = 'left']", "CBA"),
        ("*['left'=name(.)]", "CBA"),
        ("*[name(.)=&quot;left&quot;]", "CBA"),
    ] {
        let xml = literal_sheet(key);
        assert_eq!(
            execute(
                &compiler_program(&xml, false),
                &source,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        sort_controls(&compiler_program(&xml, true), &source, expected);
    }
    for key in [
        "*[name(.) = 'p:left']",
        "*[name(.) != 'left']",
        "*[name(.)='left'][1]",
        "*[name(.)='']",
        "*[local-name(.)='left']",
    ] {
        let xml = literal_sheet(key);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{key}"
        );
    }
}
