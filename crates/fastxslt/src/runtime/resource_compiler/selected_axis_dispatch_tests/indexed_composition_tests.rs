//! Bounded longer indexed navigation compositions using shared path semantics.
use super::*;

#[test]
fn selected_b22_indexed_sibling_chains() {
    let source = input(
        "<r><n0/><n1/><n2/>text<!--c--><n3/><n4/><n5/><n6/><n7 xmlns='urn:n7'/><n8/><n9/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, name) in [
            (
                "preceding-sibling::*[2]/following-sibling::*[4]/preceding-sibling::*[5]/following-sibling::*[4]/following-sibling::*[2]",
                "n7",
            ),
            (
                "following-sibling::*[2]/preceding-sibling::*[4]/following-sibling::*[5]/preceding-sibling::*[4]/preceding-sibling::*[2]",
                "n1",
            ),
            (
                "following-sibling::*[1]/following-sibling::*[1]/following-sibling::*[1]",
                "n7",
            ),
            (
                "preceding-sibling::*[1]/preceding-sibling::*[1]/preceding-sibling::*[1]",
                "n1",
            ),
            (
                "following-sibling::*[1]/preceding-sibling::*[1]/following-sibling::*[1]/preceding-sibling::*[1]/following-sibling::*[1]/preceding-sibling::*[1]/following-sibling::*[1]/preceding-sibling::*[1]",
                "n4",
            ),
            (
                "following-sibling::*[0]/preceding-sibling::*[1]/following-sibling::*[1]",
                "",
            ),
            (
                "following-sibling::*[1]/preceding-sibling::*[99]/following-sibling::*[1]",
                "",
            ),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n4"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            let expected = if name.is_empty() {
                "|n4".to_string()
            } else {
                format!("1/1:{name};|n4")
            };
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, &expected);
            for excluded in [
                "following-sibling::*[1]/parent::*[1]/following-sibling::*[1]".to_string(),
                "following-sibling::*[1]/preceding-sibling::*/following-sibling::*[1]".to_string(),
                std::iter::repeat_n("following-sibling::*[1]", 9)
                    .collect::<Vec<_>>()
                    .join("/"),
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(selection, &excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b22_following_parent_child() {
    let source = input("<r><m/><a><b/><c xmlns='urn:c'/></a><d/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (n, m, name) in [
            (1, 1, "m"),
            (1, 2, "a"),
            (2, 1, "b"),
            (2, 2, "c"),
            (3, 1, "b"),
            (4, 2, "a"),
            (0, 1, ""),
            (99, 1, ""),
            (1, 0, ""),
            (2, 3, ""),
        ] {
            let selection = format!("following::*[{n}]/../*[{m}]");
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            let expected = if name.is_empty() {
                "|m".to_string()
            } else {
                format!("1/1:{name};|m")
            };
            controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, &expected);
            let root = xml
                .replace("<xsl:for-each select=\"r/m\">", "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            for excluded in [
                "preceding::*[2]/../*[1]",
                "following::*[1]/../*",
                "following::*[1]/parent::*/child::*[1]",
                "following::*[1]/../*[1]/a",
                "following::*[1]/../*[-1]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(&selection, excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b22_preceding_parent_following() {
    let source = input("<r><m/><a><b/><c/></a><d k='v'/><e xmlns='urn:e'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (n, prefix) in [
            (0, ""),
            (1, "1/2:d;2/2:e;"),
            (2, "1/2:d;2/2:e;"),
            (3, ""),
            (4, ""),
            (99, ""),
        ] {
            let selection = format!("preceding::*[{n}]/../following::*");
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/d"><xsl:apply-templates select="{selection}" mode="visit"/>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:template></xsl:stylesheet>"#
            );
            controls(
                &selected(&[(PRINCIPAL, &xml)]).unwrap(),
                &source,
                &format!("{prefix}|d"),
            );
            controls(
                &selected(&[(PRINCIPAL, &xml.replace("r/d", "//d/@k"))]).unwrap(),
                &source,
                &format!("{prefix}|k"),
            );
            let root = xml
                .replace("<xsl:for-each select=\"r/d\">", "")
                .replace("</xsl:for-each>", "");
            controls(&selected(&[(PRINCIPAL, &root)]).unwrap(), &source, "|");
            for excluded in [
                "preceding::*[2]/../following::*[1]",
                "preceding::*[2]/../following::d",
                "preceding::*[2]/parent::*/following::*",
                "following::*[2]/../following::*",
                "preceding::*[-1]/../following::*",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace(&selection, excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn indexed_preceding_then_descendant_dispatch_resets_axis_focus() {
    let source = input("<r><g><a/><east>A</east><!--skip--><x/><east>B</east></g><tail/><d/></r>");
    let path = "preceding::*[2]/../descendant::*[1]/following-sibling::east";
    let xml = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/d">
      <xsl:apply-templates select="{path}"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template>
      <xsl:template match="east"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template>
    </xsl:stylesheet>"#
    );
    for (from, to, expected) in [
        ("[2]", "[2]", "1/2:A;2/2:B;|d"),
        ("[1]", "[2]", "1/1:B;|d"),
        ("[2]", "[1]", "|d"),
        ("[2]", "[99]", "|d"),
        ("[1]", "[99]", "|d"),
    ] {
        let style = xml.replace(from, to);
        controls(
            &selected(&[(PRINCIPAL, &style)]).unwrap(),
            &source,
            expected,
        );
    }
    for style in [
        xml.replace("1.0", "2.0"),
        xml.replace("[2]", "[0]"),
        xml.replace("[1]", "[4294967296]"),
        xml.replace("descendant::", "child::"),
        xml.replace("following-sibling::east", "following-sibling::*"),
        xml.replace("::east", r#"::east" mode="m"#),
        xml.replace("/../", "/parent::*/"),
    ] {
        let error = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031", "{style}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn sibling_values_use_axis_proximity_and_skip_non_elements() {
    let source =
        input("<r><a>A<b>B</b></a>skip<c>C</c><!--skip--><d/>skip<e>E</e><?skip x?><f>F</f></r>");
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/d">
      <xsl:value-of select="preceding-sibling::*[1]"/>|<xsl:value-of select="preceding-sibling::*[2]"/>|<xsl:value-of select="following-sibling::*[1]"/>|<xsl:value-of select="following-sibling::*[2]"/>|<xsl:value-of select="name()"/>
      </xsl:for-each></xsl:template></xsl:stylesheet>"#;
    controls(
        &selected(&[(PRINCIPAL, xml)]).unwrap(),
        &source,
        "C|AB|E|F|d",
    );
    controls(
        &selected(&[(PRINCIPAL, &xml.replace("[2]", "[3]"))]).unwrap(),
        &source,
        "C||E||d",
    );
    for excluded in [
        "preceding-sibling::*[0]",
        "preceding-sibling::*[4294967296]",
        "preceding-sibling::*[1][2]",
        "(preceding-sibling::*)[2]",
        "preceding-sibling::a[2]",
        "preceding-sibling::*[$n]",
    ] {
        let style = xml.replace("preceding-sibling::*[2]", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().code,
            "FXAR0031",
            "{excluded}"
        );
    }
    let forward = xml.replace("1.0", "2.0");
    assert_eq!(
        selected(&[(PRINCIPAL, &forward)]).unwrap_err().code,
        "FXAR0031"
    );
}

#[test]
fn rooted_first_child_dispatch_filters_per_parent() {
    let source = input(
        "<r xmlns:p='urn:p'><g><p:a/><a><n>A</n><n>B</n></a><a><n>skip</n></a></g><g><a><n>C</n><n>D</n></a></g><g/></r>",
    );
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
       <xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="/r/g/a[1]/n"/></xsl:template>
       <xsl:template match="n"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template>
    </xsl:stylesheet>"#;
    for (path, expected) in [
        ("/r/g/a[1]/n", "1/4:A;2/4:B;3/4:C;4/4:D;"),
        ("/r/g/a[1]/n[1]", "1/2:A;2/2:C;"),
        ("/r/g[1]/a[1]/n[1]", "1/1:A;"),
        ("/r/g[1]/missing/n", ""),
    ] {
        let sheet = xml.replace("/r/g/a[1]/n", path);
        controls(
            &selected(&[(PRINCIPAL, &sheet)]).unwrap(),
            &source,
            expected,
        );
    }
    for path in [
        "/r[1]/g/a/n",
        "/r/g/a[1][1]/n",
        "/r/g/a[2]/n",
        "/r/g/*[1]/n",
        "/r/g/a[1]/@n",
        "/r/g/a[1]/n/b/c/d/e/f",
        "(/r/g/a)[1]/n",
    ] {
        let sheet = xml.replace("/r/g/a[1]/n", path);
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().code,
            "FXAR0031",
            "{path}"
        );
    }
    for extra in ["<xsl:sort/>", r#"<xsl:with-param name="p" select="1"/>"#] {
        let sheet = xml.replace(r#"n"/>"#, &format!(r#"n">{extra}</xsl:apply-templates>"#));
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().code,
            "FXAR0031"
        );
    }
}
