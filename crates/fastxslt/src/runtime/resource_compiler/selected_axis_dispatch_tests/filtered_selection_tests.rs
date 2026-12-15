//! Selected filter admission through shared iteration and dispatch semantics.
use super::*;

#[test]
fn selected_b23_child_attribute_equality() {
    let source = input(
        "<r xmlns:p='urn:p'><a k='yes'>one</a><a>missing</a><a k=''>empty</a><a k='no'>no</a><a p:k='yes'>wrong</a><a xmlns='urn:n' k='yes'>wrong</a><a k='yes'>two</a><a k='雪'>snow</a></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("a[@k='yes']", "1/2:one;2/2:two;|r"),
            ("a[@k=&quot;yes&quot;]", "1/2:one;2/2:two;|r"),
            ("a[@k='']", "1/1:empty;|r"),
            ("a[@k='absent']", "|r"),
            ("a[@k='雪']", "1/1:snow;|r"),
        ] {
            for dispatch in [false, true] {
                let body = r#"<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;"#;
                let instruction = if dispatch {
                    format!(r#"<xsl:apply-templates select="{selection}" mode="visit"/>"#)
                } else {
                    format!(r#"<xsl:for-each select="{selection}">{body}</xsl:for-each>"#)
                };
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">{instruction}|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template><xsl:template match="*" mode="visit">{body}</xsl:template></xsl:stylesheet>"#
                );
                controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
                for excluded in [
                    "a[@k!='yes']",
                    "a[@p:k='yes']",
                    if dispatch {
                        "*[@p:k='yes']"
                    } else {
                        "*[@k='yes']"
                    },
                    "a[@k='yes'][1]",
                    "a[@k='yes']/b",
                    "a[@k=$v]",
                    "a[@k='yes' and @x]",
                ] {
                    let error =
                        selected(&[(PRINCIPAL, &xml.replace(selection, excluded))]).unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn wildcard_child_attribute_string_dispatch() {
    let source = input("<r><a cell='1'/><b cell='01'/><c/><d cell=''/><e cell='1'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for (literal, expected) in [("'1'", "1/2:a;2/2:e;"), ("&quot;&quot;", "1/1:d;")] {
            let sheet = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="*[@cell={literal}]" mode="v"/></xsl:for-each></xsl:template><xsl:template match="*" mode="v"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            controls(&compiled, &source, expected);
        }
    }
}

#[test]
fn rooted_dispatch_requires_a_direct_named_element_child() {
    let source = input(
        "<r xmlns:p='urn:p'><seed/><item id='A'><photo/><photo/><item id='B'><photo/></item></item><item photo='yes'>photo<?photo ok?></item><item><x><photo/></x></item><item><p:photo/></item><p:item><photo/></p:item><item id='C'><x/><photo/></item></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/seed"><xsl:apply-templates select="//item[photo]"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#,
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        controls(&program, &source, "A:1/3;B:2/3;C:3/3;|seed");
        controls(&program, &input("<r><seed/><item/></r>"), "|seed");
    }
}

#[test]
fn rooted_child_existence_dispatch_bounds() {
    let compile = |path: &str, attrs: &str, body: &str| {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p"><xsl:template match="/"><xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates></xsl:template></xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &sheet)])
    };
    let name = "a".repeat(4096 - "//a[]".len());
    assert!(compile(&format!("//a[{name}]"), "", "").is_ok());
    for (path, attrs, body) in [
        (format!("//a[{name}b]").as_str(), "", ""),
        ("//a[p:b]", "", ""),
        ("//p:a[b]", "", ""),
        ("//a[&#xe9;]", "", ""),
        ("//a[@b]", "", ""),
        ("//a[b/c]", "", ""),
        ("//a[b][c]", "", ""),
        ("//a[b]/*", "", ""),
        ("//a[b]|//c[d]", "", ""),
        ("//a[b]", "mode='m'", ""),
        ("//a[b]", "", "<xsl:sort/>"),
        ("//a[b]", "", "<xsl:with-param name='p' select='1'/>"),
    ] {
        let failure = compile(path, attrs, body).unwrap_err();
        assert_eq!(failure.category, FailureCategory::Unsupported, "{path}");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}

fn check_child_position_dispatch(paths: &[(&str, &str, &str)]) {
    let many =
        input("<r xmlns:p='urn:p'><a>A</a><a>B</a>text<p:a>skip</p:a><b/><a>C</a><!--x--><b/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for &(path, expected, only) in paths {
            let sheet = format!(
                r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="r"><xsl:apply-templates select="{path}"/>|<xsl:value-of select="name()"/></xsl:template><xsl:template match="a"><xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
            controls(&compiled, &many, expected);
            controls(&compiled, &input("<r><a>X</a></r>"), only);
            controls(&compiled, &input("<r><b/></r>"), "|r");
        }
    }
}

#[test]
fn selected_named_child_dispatch_from_end() {
    check_child_position_dispatch(&[
        ("a[last()]", "C:1/1|r", "X:1/1|r"),
        ("a[last()-1]", "B:1/1|r", "|r"),
    ]);
}

#[test]
fn selected_sequential_child_positions_use_filtered_focus() {
    check_child_position_dispatch(&[
        ("a[1][1]", "A:1/1|r", "X:1/1|r"),
        ("a[1][last()]", "A:1/1|r", "X:1/1|r"),
        ("a[last()][1]", "C:1/1|r", "X:1/1|r"),
        ("a[last()][last()]", "C:1/1|r", "X:1/1|r"),
        ("a[last()-1][1]", "B:1/1|r", "|r"),
        ("a[last()-1][last()]", "B:1/1|r", "|r"),
    ]);
}

#[test]
fn selected_named_child_dispatch_from_end_bounds() {
    let compile = |path: &str, attrs: &str, body: &str| {
        let sheet = format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p"><xsl:template match="/"><xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates></xsl:template></xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &sheet)])
    };
    let name = "a".repeat(4096 - "[last()]".len());
    assert!(compile(&format!("{name}[last()]"), "", "").is_ok());
    for (path, attrs, body) in [
        (format!("{name}a[last()]").as_str(), "", ""),
        ("p:a[last()]", "", ""),
        ("&#xe9;[last()]", "", ""),
        ("a[last()-2]", "", ""),
        ("a[last()][2]", "", ""),
        ("a[2][last()]", "", ""),
        ("a[1][last()-1]", "", ""),
        ("a[last()][1][1]", "", ""),
        ("a[last()][last()]", "mode='m'", ""),
        ("a[1][last()]", "", "<xsl:sort/>"),
        ("a/b[last()]", "", ""),
        ("a[last()]/b", "", ""),
        ("a[last()]|b[last()]", "", ""),
        ("a[last()]", "mode='m'", ""),
        ("a[last()]", "", "<xsl:sort/>"),
        ("a[last()]", "", "<xsl:with-param name='p' select='1'/>"),
    ] {
        let failure = compile(path, attrs, body).unwrap_err();
        assert_eq!(failure.category, FailureCategory::Unsupported, "{path}");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn named_child_attribute_wildcard_dispatch_keeps_attribute_focus() {
    let source = input(
        "<r xmlns:p='urn:p'><n a='A'/><n/><p:n a='wrong'/><n p:b='B'><n a='nested'/></n></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
          <xsl:output method="text"/>
          <xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="n/@*"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template>
          <xsl:template match="@*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>=<xsl:value-of select="."/>;</xsl:template>
        </xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        controls(&compiled, &source, "1/2:a=A;2/2:p:b=B;|r");
        controls(&compiled, &input("<r><other a='wrong'/></r>"), "|r");
    }
}

#[test]
fn named_child_attribute_dispatch_preserves_legacy_attachment() {
    let source = input("<doc a='kept'/>");
    for (before, expected) in [
        ("", r#"<out a="kept"></out>"#),
        ("<child/>", "<out><child></child></out>"),
    ] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/"><out>{before}<xsl:apply-templates select="doc/@*"/></out></xsl:template>
        <xsl:template match="@*"><xsl:copy/></xsl:template></xsl:stylesheet>"#
        );
        controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
    }
}

#[test]
fn named_child_attribute_wildcard_dispatch_is_select_only() {
    let compile = |path: &str, attrs: &str, body: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="1.0"><xsl:template match="/"><xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates></xsl:template></xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    let name = "n".repeat(4093);
    assert!(compile(&format!("{name}/@*"), "", "").is_ok());
    for (path, attrs, body) in [
        (format!("{name}n/@*").as_str(), "", ""),
        ("p:n/@*", "", ""),
        ("n/m/@*", "", ""),
        ("n/@*[1]", "", ""),
        ("n/@*", "mode='m'", ""),
        ("n/@*", "", "<xsl:sort/>"),
        ("n/@*", "", "<xsl:with-param name='v' select='1'/>"),
    ] {
        assert_eq!(
            compile(path, attrs, body).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn rooted_attribute_filter_dispatch_uses_document_focus() {
    let source = input(
        "<r xmlns:p='urn:p'><a k='yes'>one</a><a/><a p:k='yes'/><a k=''>empty</a><b><a k='yes'>nested</a></b><a k='yes'>two</a></r>",
    );
    let compile = |path: &str, attrs: &str, body: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/b"><xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template>
        <xsl:template match="a"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:template>
        </xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    let path = "/r/a[@k='yes']";
    for (selector, expected) in [
        (path, "1/2:one;2/2:two;|b"),
        ("/r/a[@k = '']", "1/1:empty;|b"),
        ("/r/a[@k='no']", "|b"),
    ] {
        controls(&compile(selector, "", "").unwrap(), &source, expected);
    }
    let name = "r".repeat(4096 - path.len());
    assert!(compile(&format!("/{name}r/a[@k='yes']"), "", "").is_ok());
    for (selector, attrs, body) in [
        (format!("/{name}rr/a[@k='yes']").as_str(), "", ""),
        ("/r/p:a[@k='yes']", "", ""),
        ("/r/a[@k='yes'][1]", "", ""),
        ("/r/a[@k='雪']", "", ""),
        (path, "mode='m'", ""),
        (path, "", "<xsl:sort/>"),
        (path, "", "<xsl:with-param name='v' select='1'/>"),
    ] {
        assert_eq!(
            compile(selector, attrs, body).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn descendant_text_dispatch_distinguishes_parent_and_document() {
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="r/p/f"/></xsl:template>
        <xsl:template match="f"><xsl:apply-templates select="..//text()"/>|<xsl:apply-templates select="//text()"/>|<xsl:value-of select="name(.)"/></xsl:template>
        </xsl:stylesheet>"#;
    let program = selected(&[(PRINCIPAL, xml)]).unwrap();
    controls(
        &program,
        &input("<r>outside<p>A<f/>B<!--skip--><i>雪</i></p>end</r>"),
        "AB雪|outsideAB雪end|f",
    );
    controls(&program, &input("<r><p><f/></p></r>"), "||f");
    for path in ["..//text()", "//text()"] {
        for replacement in [
            format!("{path}[1]"),
            format!("{path}/.."),
            format!(r#"{path}" mode="visit"#),
        ] {
            let changed = xml.replace(
                &format!(r#"select="{path}""#),
                &format!(r#"select="{replacement}""#),
            );
            assert_eq!(
                selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn two_child_descendant_text_dispatch_keeps_source_order() {
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="r/a//text()"/>|<xsl:value-of select="position()"/></xsl:template>
        <xsl:template match="text()"><xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
        </xsl:stylesheet>"#;
    let program = selected(&[(PRINCIPAL, xml)]).unwrap();
    controls(
        &program,
        &input("<r xmlns:p='urn:p'>skip<a>A<x>B</x><!--skip-->C</a><p:a>wrong</p:a><a>D</a></r>"),
        "A:1/4;B:2/4;C:3/4;D:4/4;|1",
    );
    controls(&program, &input("<r><a/><x><a>wrong</a></x></r>"), "|1");
    for excluded in [
        "r/a//text()[1]",
        "r/a/b//text()",
        "r/*//text()",
        r#"r/a//text()" mode="m"#,
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &xml.replace("r/a//text()", excluded))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn explicit_child_pi_dispatch_counts_only_pi_siblings() {
    let source = input("<?first a?><!--gap--><r><?nested b?></r><?second c?>");
    let compile = |path: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/">[<xsl:apply-templates select="{path}"/>]</xsl:template>
        <xsl:template match="processing-instruction()"><xsl:value-of select="name()"/>:<xsl:value-of select="."/></xsl:template>
        </xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    for (index, expected) in [
        ("1", "[first:a]"),
        ("2", "[second:c]"),
        ("3", "[]"),
        ("4294967295", "[]"),
    ] {
        let path = format!("./processing-instruction()[{index}]");
        controls(&compile(&path).unwrap(), &source, expected);
    }
    for path in [
        "./processing-instruction()[0]",
        "./processing-instruction()[+1]",
        "./processing-instruction()[4294967296]",
        "./processing-instruction()[2][1]",
        "./processing-instruction('first')[1]",
        &format!("./processing-instruction()[{}1]", "0".repeat(4096)),
    ] {
        assert_eq!(
            compile(path).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn rooted_descendant_child_dispatch_preserves_document_order() {
    let compile = |path: &str, attrs: &str, body: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/start"><xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template>
        <xsl:template match="b"><xsl:value-of select="position()"/>:<xsl:value-of select="."/>;</xsl:template>
        </xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    let path = "//a/b";
    let program = compile(path, "", "").unwrap();
    let source = input(
        "<r xmlns:p='urn:p'><start/><b>skip</b><a><b>A</b><a><b>B</b></a><b>C</b><p:b>skip</p:b></a><p:a><b>skip</b></p:a></r>",
    );
    controls(&program, &source, "1:A;2:B;3:C;|start");
    controls(
        &program,
        &input("<r><start/><a><c><b/></c></a></r>"),
        "|start",
    );
    let name = "a".repeat(4092);
    assert!(compile(&format!("//{name}/b"), "", "").is_ok());
    for (selector, attrs, body) in [
        (format!("//{name}a/b").as_str(), "", ""),
        ("//p:a/b", "", ""),
        ("//a/p:b", "", ""),
        ("//a/b/c", "", ""),
        ("//a/b[1]", "", ""),
        (path, "mode='m'", ""),
        (path, "", "<xsl:sort/>"),
        (path, "", "<xsl:with-param name='v' select='1'/>"),
    ] {
        assert_eq!(
            compile(selector, attrs, body).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn namespace_iteration_uses_qualified_focus_and_restores_its_owner() {
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="namespace::*">unexpected</xsl:for-each><xsl:for-each select="r/c">
        <xsl:for-each select="namespace::*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>=<xsl:value-of select="."/><xsl:text>;</xsl:text></xsl:for-each>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#;
    let program = selected(&[(PRINCIPAL, xml)]).unwrap();
    let source = input("<r xmlns:p='urn:old' xmlns:q='urn:q'><c xmlns:p='urn:new'/></r>");
    controls(
        &program,
        &source,
        "1/3:p=urn:new;2/3:q=urn:q;3/3:xml=http://www.w3.org/XML/1998/namespace;|c",
    );
    for replacement in [
        r#"select="namespace::p">"#,
        r#"select="namespace::*[1]">"#,
        r#"select="namespace::*"><xsl:sort select="name()"/>"#,
        r#"select="namespace::*"><xsl:copy/>"#,
        r#"select="namespace::*"><xsl:value-of select="count(*)"/>"#,
        r#"select="namespace::*"><xsl:value-of select="name(.)"/>"#,
        r#"select="namespace::*"><out/>"#,
    ] {
        let changed = xml.replace(r#"select="namespace::*">"#, replacement);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn namespace_uri_context_read_distinguishes_node_name_from_binding_value() {
    let source = input("<r xmlns:p='urn:p'><p:c/></r>");
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/*"><xsl:value-of select="namespace-uri(.)"/>|<xsl:for-each select="namespace::*"><xsl:text>[</xsl:text><xsl:value-of select="namespace-uri(.)"/>]<xsl:value-of select="."/>;</xsl:for-each>|<xsl:value-of select="namespace-uri(.)"/></xsl:for-each></xsl:template>
        </xsl:stylesheet>"#;
    for expression in ["namespace-uri(.)", "namespace-uri()"] {
        let sheet = xml.replace("namespace-uri(.)", expression);
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        controls(
            &program,
            &source,
            "urn:p|[]urn:p;[]http://www.w3.org/XML/1998/namespace;|urn:p",
        );
    }
    for excluded in [
        "namespace-uri(..)",
        "namespace-uri(*)",
        "namespace-uri(./.)",
    ] {
        let sheet = xml.replace("namespace-uri(.)", excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn attribute_relative_axes_normalize_across_owners() {
    let compile = |path: &str, attrs: &str, body: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/start"><xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates></xsl:for-each></xsl:template>
        <xsl:template match="node()">[<xsl:value-of select="name(.)"/>]</xsl:template></xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    let source = input(
        "<r><start a='1' b='2'/><g><one/>t<!--c--><?pi test?><two x='1' y='2'><inside/></two></g><end/></r>",
    );
    let stem = "@*/ancestor::*/g/*[2]/@*/";
    for (tail, expected) in [
        ("preceding::*", "[start][one]"),
        ("preceding::text()", "[]"),
        ("preceding::comment()", "[]"),
        ("preceding::processing-instruction()", "[pi]"),
        ("preceding::node()", "[start][one][][][pi]"),
        ("following::node()", "[inside][end]"),
    ] {
        controls(
            &compile(&format!("{stem}{tail}"), "", "").unwrap(),
            &source,
            expected,
        );
    }
    let path = format!("{stem}following::*");
    controls(
        &compile(&path, "", "").unwrap(),
        &input("<r><start a='1'/><g><a/><b a='1'/></g><g><c/><d a='2'/></g><end/></r>"),
        "[g][c][d][end]",
    );
    // The second owner contributes new preceding nodes, unlike following.
    controls(
        &compile(&format!("{stem}preceding::*"), "", "").unwrap(),
        &input("<r><start a='1'/><g><a/><b a='1'/></g><g><c/><d a='2'/></g><end/></r>"),
        "[start][g][a][b][c]",
    );
    for invalid in [
        path.replace("[2]", "[0]"),
        path.replace("[2]", "[4294967296]"),
        path.replace("[2]", "[last()]"),
        path.replace("/g/", "/p:g/"),
        path.replace("/g/", "/g/g/"),
        path.replace("following::*", "following::a"),
        path.replace("/g/", &format!("/{}/", "g".repeat(4096))),
    ] {
        assert_eq!(
            compile(&invalid, "", "").unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for (attrs, body) in [
        ("mode='m'", ""),
        ("", "<xsl:sort/>"),
        ("", "<xsl:with-param name='v' select='1'/>"),
    ] {
        assert_eq!(
            compile(&path, attrs, body).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn filtered_child_union_merges_overlapping_matches_in_document_order() {
    let compile = |path: &str, attrs: &str, body: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r"><xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates></xsl:for-each></xsl:template>
        <xsl:template match="a"><xsl:value-of select="position()"/>:<xsl:value-of select="@id"/>;</xsl:template></xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    let source = input(
        "<r><a id='1'><b k='y'>foo</b></a><a id='2'><b k='n'>bar</b></a><a id='3'><b k='y'>bar</b></a><a id='4'><b>x|y</b></a></r>",
    );
    let path = "a[b='bar']|a[b/@k='y']";
    for (selector, expected) in [
        (path, "1:1;2:2;3:3;"),
        ("a[b/@k='n']|a[b/@k='y']", "1:1;2:2;3:3;"),
        ("a[b='x|y']|a[b='foo']", "1:1;2:4;"),
    ] {
        controls(&compile(selector, "", "").unwrap(), &source, expected);
    }
    for invalid in [
        "a[b='bar']|a[b='foo']|a[b='x']",
        "a[b='bar']|a[b/c='foo']",
        "a[b='bar']|a[b='foo'][1]",
        "a[b='bar']|a[b=$v]",
    ] {
        assert_eq!(
            compile(invalid, "", "").unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for (attrs, body) in [
        ("mode='m'", ""),
        ("", "<xsl:sort/>"),
        ("", "<xsl:with-param name='v' select='1'/>"),
    ] {
        assert_eq!(
            compile(path, attrs, body).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn filtered_child_union_uses_unfiltered_step_positions() {
    let path = "a[(b/@k='y' and position()=last())]|a[(b/@k='y' and position()=1)]";
    let compile = |selector: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="r">[<xsl:apply-templates select="{selector}"/>]</xsl:template>
        <xsl:template match="a"><xsl:value-of select="@id"/></xsl:template></xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    let program = compile(path).unwrap();
    for (source, expected) in [
        (
            "<r><a id='1'><b k='y'/></a><a id='2'><b k='y'/></a><a id='3'><b k='y'/></a></r>",
            "[13]",
        ),
        ("<r><a/><a id='2'><b k='y'/></a><a/></r>", "[]"),
        ("<r><z/><a id='s'><b k='y'/></a><z/></r>", "[s]"),
    ] {
        controls(&program, &input(source), expected);
    }
    for invalid in [
        path.replace("=1)", "=2)"),
        path.replace("b/@k", "b"),
        path.replace(" and ", " or "),
        path.replace("=1)]", "=1)][1]"),
    ] {
        assert_eq!(
            compile(&invalid).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn first_named_child_dispatch_filters_per_parent_before_combining_focus() {
    let many = input(
        "<r xmlns:p='urn:p'><g><p:a>skip</p:a><b/><a>A</a><a>B</a></g><g/><p:g><a>skip</a></p:g><g>text<a>C</a><a>D</a></g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:p"><xsl:output method="text"/><xsl:template match="r"><xsl:apply-templates select="g/a[1]"/>|<xsl:value-of select="name()"/></xsl:template><xsl:template match="a"><xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        controls(&program, &many, "A:1/2;C:2/2;|r");
        controls(&program, &input("<r><g><b/></g></r>"), "|r");
        let name = "a".repeat(4096 - "g/[1]".len());
        let within = sheet.replace("g/a[1]", &format!("g/{name}[1]"));
        assert!(selected(&[(PRINCIPAL, &within)]).is_ok());
        let overlong = format!("g/{name}a[1]");
        for path in [
            overlong.as_str(),
            "g/p:a[1]",
            "p:g/a[1]",
            "g/&#xe9;[1]",
            "g/*[1]",
            "g/a[2]",
            "g/a[last()]",
            "g/a[1][1]",
            "g/a/b[1]",
            "g//a[1]",
        ] {
            let error = selected(&[(PRINCIPAL, &sheet.replace("g/a[1]", path))]).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{path}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
        for replacement in [
            r#"<xsl:apply-templates select="g/a[1]" mode="m"/>"#,
            r#"<xsl:apply-templates select="g/a[1]"><xsl:sort/></xsl:apply-templates>"#,
        ] {
            let changed = sheet.replace(r#"<xsl:apply-templates select="g/a[1]"/>"#, replacement);
            assert_eq!(
                selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn rooted_grandchild_count_dispatch_uses_only_element_steps() {
    let source = input(
        "<r xmlns:p='urn:p'><seed/><a><b><c/><d/></b></a><e><f>text<!--c--><?pi x?></f></e><g><p:h><p:i/></p:h></g></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        let compile = |path: &str, attrs: &str, body: &str| {
            let sheet = format!(
                r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
                <xsl:output method="text"/>
                <xsl:template match="/"><xsl:for-each select="r/seed"><xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template>
                <xsl:template match="*"><xsl:value-of select="name(.)"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
                </xsl:stylesheet>"#
            );
            selected(&[(PRINCIPAL, &sheet)])
        };
        let path = "//*[count(./*/*) &gt; 0]";
        for selection in [path, "//*[count(./*/*)>0]"] {
            let program = compile(selection, "", "").unwrap();
            controls(&program, &source, "r:1/3;a:2/3;g:3/3;|seed");
            controls(&program, &input("<r><seed>text</seed></r>"), "|seed");
        }
        for (selection, attrs, body) in [
            ("//*[count(./*)>0]", "", ""),
            ("//*[count(./*/*/*)>0]", "", ""),
            ("//*[count(./a/*)>0]", "", ""),
            ("//*[count(./*/*)>=0]", "", ""),
            ("//*[count(./*/*)>1]", "", ""),
            ("//*[count(./*/*)>0][1]", "", ""),
            (path, "mode='m'", ""),
            (path, "", "<xsl:sort/>"),
        ] {
            let failure = compile(selection, attrs, body).unwrap_err();
            assert_eq!(failure.category, FailureCategory::Unsupported);
            assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
        }
    }
}
