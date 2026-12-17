use super::*;

const SORT: &str = r#"<xsl:sort select="*[$index]" data-type="text"/>"#;
fn sheet(dispatch: bool, global: bool) -> String {
    let binding = r#"<xsl:variable name="index" select="2"/>"#;
    let (top, local) = if global { (binding, "") } else { ("", binding) };
    let body = if dispatch {
        format!(
            r#"<xsl:template match="/">{local}<xsl:apply-templates select="doc/a">{SORT}</xsl:apply-templates></xsl:template>
        <xsl:template match="doc/a"><xsl:value-of select="@id"/></xsl:template>"#
        )
    } else {
        format!(
            r#"<xsl:template match="doc">{local}<xsl:for-each select="a">{SORT}<xsl:value-of select="@id"/></xsl:for-each></xsl:template>"#
        )
    };
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/>{top}{body}</xsl:stylesheet>"#
    )
}

#[test]
fn position_key_resolves_visible_bindings_and_preserves_ties() {
    let input=Document::from_parsed(parse_document("urn:position",br#"<doc><a id="a"><k>0</k><v>b</v></a><a id="b"><k>1</k><v>a</v></a><a id="c"/><a id="d"><k>2</k><v>a</v></a></doc>"#,super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for dispatch in [false, true] {
        for global in [false, true] {
            let style = sheet(dispatch, global);
            assert_eq!(
                execute(
                    &compiler_program(&style, false),
                    &input,
                    "ordinary",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "cbda"
            );
            sort_controls(&compiler_program(&style, true), &input, "cbda");
        }
    }
}

#[test]
fn position_key_keeps_scope_and_shape_guards() {
    for dispatch in [false, true] {
        let style = sheet(dispatch, false);
        for excluded in [
            style.replace("1.0", "2.0"),
            style.replace("$index", "$missing"),
            style.replace("*[$index]", "*[$index+1]"),
            style.replace("*[$index]", "v[$index]"),
            style.replace("data-type=\"text\"", "data-type=\"number\""),
            style.replace(
                "data-type=\"text\"",
                "data-type=\"text\" order=\"descending\"",
            ),
            style.replace(SORT, &SORT.repeat(2)),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}
