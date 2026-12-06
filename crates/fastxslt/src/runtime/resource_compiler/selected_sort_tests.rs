//! Selected numeric sort integration and policy qualification.
use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

#[test]
fn selected_b30_numeric_context_sort() {
    let source = Document::from_parsed(parse_document("urn:b30:sort",b"<r><n id='A'>2</n><n id='B'>bad</n><n id='C'>2</n><n id='D'>-1</n><n id='E'/><n id='F'> 3 </n></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let style = |sort: &str, body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n">{sort}{body}</xsl:for-each></xsl:template></xsl:stylesheet>"#
            )
        };
        let body = r#"<xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;"#;
        for (sort, expected) in [
            (
                r#"<xsl:sort data-type="number"/>"#,
                "B:1/6;E:2/6;D:3/6;A:4/6;C:5/6;F:6/6;",
            ),
            (
                r#"<xsl:sort select="." data-type="number" order="ascending"/>"#,
                "B:1/6;E:2/6;D:3/6;A:4/6;C:5/6;F:6/6;",
            ),
            (
                r#"<xsl:sort select="." data-type="number" order="descending"/>"#,
                "F:1/6;A:2/6;C:3/6;D:4/6;B:5/6;E:6/6;",
            ),
        ] {
            let compiled = selected(&[(PRINCIPAL, &style(sort, body))]).unwrap();
            sort_controls(&compiled, &source, expected);
        }
        for sort in [
            r#"<xsl:sort select="@p:v" data-type="text"/>"#,
            r#"<xsl:sort select="@p:v" data-type="number"/>"#,
            r#"<xsl:sort data-type="number" order="{$order}"/>"#,
            r#"<xsl:sort data-type="number" lang="{$lang}"/>"#,
            r#"<xsl:sort data-type="number"/><xsl:sort data-type="number"/><xsl:sort data-type="number"/><xsl:sort data-type="number"/><xsl:sort data-type="number"/>"#,
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style(sort, body))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
        for content in [
            r#"x<xsl:sort data-type="number"/>"#,
            r#"<xsl:sort data-type="number">x</xsl:sort>"#,
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style(content, body))])
                    .unwrap_err()
                    .category,
                FailureCategory::Invalid
            );
        }
        let error = selected(&[(
            PRINCIPAL,
            &style(
                r#"<xsl:sort data-type="number"/>"#,
                r#"<xsl:value-of select="$missing"/>"#,
            ),
        )])
        .unwrap_err();
        assert_eq!(error.category, FailureCategory::Invalid);
        assert!(format!("{error:?}").contains("XPST0008"));
    }
}

fn sort_controls(compiled: &StylesheetProgram, source: &Document, expected: &str) {
    let mut control = InvocationControl::unbounded();
    assert_eq!(
        execute(compiled, source, "measure", &mut control).unwrap(),
        expected
    );
    for domain in [
        WorkDomain::XPathNodeVisit,
        WorkDomain::XPathOperation,
        WorkDomain::ResultNode,
    ] {
        let used = control.consumed(domain);
        assert!(used > 0, "{domain:?}");
        for limit in [used - 1, used] {
            let mut limits = WorkLimits::unbounded();
            match domain {
                WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                WorkDomain::XPathOperation => limits.xpath_operations = limit,
                WorkDomain::ResultNode => limits.result_nodes = limit,
                _ => unreachable!(),
            }
            let result = execute(
                compiled,
                source,
                "limit",
                &mut InvocationControl::new(CancellationToken::new(), limits),
            );
            if limit == used {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        assert!(
            execute(
                compiled,
                source,
                "cancel",
                &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
    }
    assert_eq!(
        execute(
            compiled,
            source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn selected_b30_numeric_attribute_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:attribute-sort",b"<r xmlns:p='urn:p'><n id='A' k='2'>keep</n><n id='B'/><n id='C' k='2'/><n id='D' k='-1'/><n id='E' k=''/><n id='F' k='bad'/><n id='G' p:k='9'/><n id='H' k=' 3 '/></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            (
                "ascending",
                "B:1/8;E:2/8;F:3/8;G:4/8;D:5/8;A:6/8;C:7/8;H:8/8;|keep",
            ),
            (
                "descending",
                "H:1/8;A:2/8;C:3/8;D:4/8;B:5/8;E:6/8;F:7/8;G:8/8;|keep",
            ),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="@k" data-type="number" order="{order}"/><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each>|<xsl:value-of select="r/n"/></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&compiled, &source, expected);
            for key in ["@p:k", "@k+1", "../@k", "$k", "@*"] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace("select=\"@k\"", &format!("select=\"{key}\""))
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported,
                    "{key}"
                );
            }
        }
    }
}

#[test]
fn selected_b30_numeric_first_child_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:first-child-sort",b"<r xmlns:p='urn:p'><n id='A'><z>2</z><z>-99</z></n><n id='B'><g><z>1</z></g></n><n id='C'><z>2</z></n><n id='D'><z>-1</z></n><n id='E'><z/><z>7</z></n><n id='F'><z>bad</z></n><n id='G'><p:z>9</p:z></n><n id='H'><z>3</z></n><n id='I'><z xmlns='urn:p'>4</z></n></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            (
                "ascending",
                "B:1/9;E:2/9;F:3/9;G:4/9;I:5/9;D:6/9;A:7/9;C:8/9;H:9/9;",
            ),
            (
                "descending",
                "H:1/9;A:2/9;C:3/9;D:4/9;B:5/9;E:6/9;F:7/9;G:8/9;I:9/9;",
            ),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="z[1]" data-type="number" order="{order}"/><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&compiled, &source, expected);
            for key in [
                "z[2]",
                "z/x",
                "p:z[1]",
                "g/z[1]",
                "z[1][1]",
                "z[position()=1]",
            ] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace("select=\"z[1]\"", &format!("select=\"{key}\""))
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported,
                    "{key}"
                );
            }
        }
    }
}

#[test]
fn selected_b30_numeric_position_sort() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b30:position-sort",
            b"<r> <g><n id='A'/><n id='B'/><n id='C'/></g><g><n id='D'/><n id='E'/></g></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (order, expected) in [
                ("ascending", "A:1/3;B:2/3;C:3/3;|1;D:1/2;E:2/2;|2;"),
                ("descending", "C:1/3;B:2/3;A:3/3;|1;E:1/2;D:2/2;|2;"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/g"><xsl:for-each select="n"><xsl:sort select="position()" data-type="number" order="{order}"/><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each>|<xsl:value-of select="position()"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                for key in ["last()", "position(1)", "position()+1", "count(n)"] {
                    assert_eq!(
                        selected(&[(
                            PRINCIPAL,
                            &style.replace(
                                "xsl:sort select=\"position()\"",
                                &format!("xsl:sort select=\"{key}\"")
                            )
                        )])
                        .unwrap_err()
                        .category,
                        FailureCategory::Unsupported,
                        "{key}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b30_numeric_string_length_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:length-sort","<r><n id='A'>😀</n><n id='B'>ab</n><n id='C'>e\u{301}</n><n id='D'/><n id='E'>a<x>b</x>c</n><n id='F'> </n></r>".as_bytes(),super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (strip, order, expected) in [
            ("", "ascending", "D;A;F;B;C;E;"),
            ("", "descending", "E;B;C;A;F;D;"),
            (
                r#"<xsl:strip-space elements="*"/>"#,
                "ascending",
                "D;F;A;B;C;E;",
            ),
            (
                r#"<xsl:strip-space elements="*"/>"#,
                "descending",
                "E;B;C;A;D;F;",
            ),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="string-length(.)" data-type="number" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&compiled, &source, expected);
            for key in [
                "string-length()",
                "string-length(@id)",
                "string-length(.)+1",
                "string-length(x)",
            ] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace(
                            "xsl:sort select=\"string-length(.)\"",
                            &format!("xsl:sort select=\"{key}\"")
                        )
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported,
                    "{key}"
                );
            }
        }
    }
}

#[test]
fn selected_b30_numeric_following_sibling_count_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:sibling-count-sort",b"<r><g><n id='A'/><m><x/></m><n id='B'/> text <n id='C'/><!--tail--></g><g><n id='D'/><m/></g><g><n id='E'/></g></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (order, expected) in [
                ("ascending", "C:1/5;E:2/5;B:3/5;D:4/5;A:5/5;"),
                ("descending", "A:1/5;B:2/5;D:3/5;C:4/5;E:5/5;"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//n"><xsl:sort select="count(following-sibling::*)" data-type="number" order="{order}"/><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                for key in [
                    "count(following-sibling::node())",
                    "count(preceding-sibling::*)",
                    "count(following::*)",
                    "count(following-sibling::*)+1",
                ] {
                    assert_eq!(
                        selected(&[(
                            PRINCIPAL,
                            &style.replace(
                                "xsl:sort select=\"count(following-sibling::*)\"",
                                &format!("xsl:sort select=\"{key}\"")
                            )
                        )])
                        .unwrap_err()
                        .category,
                        FailureCategory::Unsupported,
                        "{key}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b30_context_text_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:text-sort",b"<r><n id='A'>b</n><n id='B'>A</n><n id='C'>a</n><n id='D'>B</n><n id='E'/><n id='F'>a</n><n id='G'>a<x>b</x></n></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let style = |sort: &str, body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n">{sort}{body}</xsl:for-each></xsl:template></xsl:stylesheet>"#
            )
        };
        let body = r#"<xsl:value-of select="@id"/>;"#;
        for (sort, expected) in [
            ("<xsl:sort/>", "E;C;F;B;G;A;D;"),
            (
                r#"<xsl:sort select="." data-type="text" order="ascending"/>"#,
                "E;C;F;B;G;A;D;",
            ),
            (
                r#"<xsl:sort data-type="text" order="descending"/>"#,
                "D;A;G;B;C;F;E;",
            ),
        ] {
            let compiled = selected(&[(PRINCIPAL, &style(sort, body))]).unwrap();
            sort_controls(&compiled, &source, expected);
        }
        for sort in [
            r#"<xsl:sort select="@p:v"/>"#,
            r#"<xsl:sort lang="en-GB"/>"#,
            r#"<xsl:sort case-order="{$case}"/>"#,
            r#"<xsl:sort data-type="{$type}"/>"#,
            r#"<xsl:sort select="name()"/>"#,
            "<xsl:sort/><xsl:sort/><xsl:sort/><xsl:sort/><xsl:sort/>",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style(sort, body))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
        let error = selected(&[(
            PRINCIPAL,
            &style("<xsl:sort/>", r#"<xsl:value-of select="$missing"/>"#),
        )])
        .unwrap_err();
        assert_eq!(error.category, FailureCategory::Invalid);
        assert!(format!("{error:?}").contains("XPST0008"));
    }
}

#[test]
fn selected_b30_attribute_text_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:attribute-text-sort",b"<r xmlns:p='urn:p'><n id='A' v='2'/><n id='B' v='10'/><n id='C'/><n id='D' v=''/><n id='E' p:v='0'/><n id='F' v='10'/></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            ("ascending", "C:1/6;D:2/6;E:3/6;B:4/6;F:5/6;A:6/6;"),
            ("descending", "A:1/6;B:2/6;F:3/6;C:4/6;D:5/6;E:6/6;"),
        ] {
            for data_type in ["", r#"data-type="text""#] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="@v" {data_type} order="{order}"/><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                for key in ["@p:v", "@*", "@v[1]", "g/x/@v", "string(@v)"] {
                    assert_eq!(
                        selected(&[(
                            PRINCIPAL,
                            &style.replace(
                                "xsl:sort select=\"@v\"",
                                &format!("xsl:sort select=\"{key}\"")
                            )
                        )])
                        .unwrap_err()
                        .category,
                        FailureCategory::Unsupported,
                        "{key}"
                    );
                }
                let error = selected(&[(
                    PRINCIPAL,
                    &style.replace(
                        "xsl:value-of select=\"@id\"",
                        "xsl:value-of select=\"$missing\"",
                    ),
                )])
                .unwrap_err();
                assert_eq!(error.category, FailureCategory::Invalid);
                assert!(format!("{error:?}").contains("XPST0008"));
            }
        }
    }
}

#[test]
fn selected_b30_child_text_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:child-text-sort",b"<r xmlns:p='urn:p'><n id='A'><v>b</v><v>a</v></n><n id='B'><v>a<x>b</x></v></n><n id='C'/><n id='D'><v/><v>z</v></n><n id='E'><p:v>a</p:v></n><n id='F'><v>b</v></n></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (order, expected) in [
                ("ascending", "C:1/6;D:2/6;E:3/6;B:4/6;A:5/6;F:6/6;"),
                ("descending", "A:1/6;F:2/6;B:3/6;C:4/6;D:5/6;E:6/6;"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="v" order="{order}"/><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                for key in ["p:*/v", "*/v", "v[1]", "x/v", "string(v)"] {
                    assert_eq!(
                        selected(&[(
                            PRINCIPAL,
                            &style.replace(
                                "xsl:sort select=\"v\"",
                                &format!("xsl:sort select=\"{key}\"")
                            )
                        )])
                        .unwrap_err()
                        .category,
                        FailureCategory::Unsupported,
                        "{key}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b30_context_name_text_sort() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b30:name-text-sort",
            b"<r xmlns:p='urn:p' b='B' a='A' p:a='P'><b>B</b><a>A</a><p:a>P</p:a><a>A2</a></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, ascending, descending) in [
            ("attribute::*", "A;B;P;", "P;B;A;"),
            ("*", "A;A2;B;P;", "P;B;A;A2;"),
        ] {
            for (order, expected) in [("ascending", ascending), ("descending", descending)] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="r"><xsl:for-each select="{selection}"><xsl:sort select="name(.)" order="{order}"/><xsl:value-of select="."/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                for key in [
                    "name()",
                    "name(@v)",
                    "local-name(.)",
                    "namespace-uri(.)",
                    "concat(name(.),'x')",
                ] {
                    assert_eq!(
                        selected(&[(
                            PRINCIPAL,
                            &style.replace(
                                "xsl:sort select=\"name(.)\"",
                                &format!("xsl:sort select=\"{key}\"")
                            )
                        )])
                        .unwrap_err()
                        .category,
                        FailureCategory::Unsupported,
                        "{key}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b30_apply_attribute_text_sort() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b30:apply-sort",
            b"<r><n id='A' v='2'/><n id='B' v='10'/><n id='C'/><n id='D' v='10'/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            ("ascending", "C:1/4;B:2/4;D:3/4;A:4/4;|1/1"),
            ("descending", "A:1/4;B:2/4;D:3/4;C:4/4;|1/1"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/n" mode="chosen"><xsl:sort select="@v" order="{order}"/></xsl:apply-templates>|<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/></xsl:template><xsl:template match="n">wrong</xsl:template><xsl:template match="n" mode="chosen"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&compiled, &source, expected);
            for key in ["@p:v", "v", "name(.)", "@*"] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace(
                            "xsl:sort select=\"@v\"",
                            &format!("xsl:sort select=\"{key}\"")
                        )
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported,
                    "{key}"
                );
            }
            for extra in [
                r#"<xsl:with-param name="p" select="'x'"/>"#,
                r#"<xsl:sort select="@id"/>"#,
            ] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace(
                            "</xsl:apply-templates>",
                            &format!("{extra}</xsl:apply-templates>")
                        )
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported
                );
            }
            let error = selected(&[(
                PRINCIPAL,
                &style.replace("select=\"@id\"", "select=\"$missing\""),
            )])
            .unwrap_err();
            assert_eq!(error.category, FailureCategory::Invalid);
            assert!(format!("{error:?}").contains("XPST0008"));
        }
    }
}

#[test]
fn selected_b30_apply_numeric_attribute_sort() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b30:apply-number-sort",
            b"<r>T<n v='2'>A</n><n v='bad'>B</n><n v='10'>C</n><n v='2'>D</n></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            ("ascending", "T:1/5;B:2/5;A:3/5;D:4/5;C:5/5;"),
            ("descending", "C:1/5;A:2/5;D:3/5;T:4/5;B:5/5;"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="r"><xsl:apply-templates><xsl:sort select="@v" data-type="number" order="{order}"/></xsl:apply-templates></xsl:template><xsl:template match="n | text()"><xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&compiled, &source, expected);
            for key in ["@p:v", ".", "v[1]", "position()", "@v+1", "@*"] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace(
                            "xsl:sort select=\"@v\"",
                            &format!("xsl:sort select=\"{key}\"")
                        )
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported,
                    "{key}"
                );
            }
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("data-type=\"number\"", "data-type=\"{$kind}\"")
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b30_apply_context_text_sort() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b30:apply-context-sort",
            b"<r>b<n>a<x>b</x></n><n/><n>b</n></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            ("ascending", ":1/4;ab:2/4;b:3/4;b:4/4;"),
            ("descending", "b:1/4;b:2/4;ab:3/4;:4/4;"),
        ] {
            for key in ["", r#"select="." data-type="text""#] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="r"><xsl:apply-templates><xsl:sort {key} order="{order}"/></xsl:apply-templates></xsl:template><xsl:template match="n | text()"><xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                for sort in [
                    r#"<xsl:sort data-type="number"/>"#,
                    r#"<xsl:sort lang="en"/>"#,
                    r#"<xsl:sort select="name(.)"/>"#,
                ] {
                    let original = format!(r#"<xsl:sort {key} order="{order}"/>"#);
                    assert_eq!(
                        selected(&[(PRINCIPAL, &style.replace(&original, sort))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b30_attribute_product_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:product-sort",b"<r xmlns:p='urn:p'><n id='A' h='2' w='3'/><n id='B' h='bad' w='2'/><n id='C' h='3' w='2'/><n id='D' h='-2' w='2'/><n id='E' w='1'/><n id='F' p:h='1' w='1'/></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for expression in ["@h*@w", " @h * @w "] {
            for (order, expected) in [
                ("ascending", "B:1/6;E:2/6;F:3/6;D:4/6;A:5/6;C:6/6;"),
                ("descending", "A:1/6;C:2/6;D:3/6;B:4/6;E:5/6;F:6/6;"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="{expression}" data-type="number" order="{order}"/><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                for key in [
                    "@h+@w",
                    "@h div @w",
                    "@h*@w*@h",
                    "@p:h*@w",
                    "2*@w",
                    "$h*@w",
                    "h*@w",
                ] {
                    assert_eq!(
                        selected(&[(
                            PRINCIPAL,
                            &style.replace(
                                &format!("select=\"{expression}\""),
                                &format!("select=\"{key}\"")
                            )
                        )])
                        .unwrap_err()
                        .category,
                        FailureCategory::Unsupported,
                        "{key}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b30_two_sort_keys() {
    let source=Document::from_parsed(parse_document("urn:b30:two-keys",b"<r><n id='A' g='b' v='1'/><n id='B' g='a' v='2'/><n id='C' g='a' v='10'/><n id='D' g='a' v='2'/><n id='E' g='a' v='bad'/><n id='F' g='b' v='2'/></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (primary, secondary, expected) in [
            (
                "ascending",
                "descending",
                "C:1/6;B:2/6;D:3/6;E:4/6;F:5/6;A:6/6;",
            ),
            (
                "descending",
                "ascending",
                "A:1/6;F:2/6;E:3/6;B:4/6;D:5/6;C:6/6;",
            ),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="@g" order="{primary}"/><xsl:sort select="@v" data-type="number" order="{secondary}"/><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&compiled, &source, expected);
            let extra = style.replace(
                "<xsl:value-of select=\"@id\"/>",
                r#"<xsl:sort select="@id"/><xsl:sort select="@id"/><xsl:sort select="@id"/><xsl:value-of select="@id"/>"#,
            );
            assert_eq!(
                selected(&[(PRINCIPAL, &extra)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
            let late = style.replace("<xsl:sort select=\"@v\"", "x<xsl:sort select=\"@v\"");
            let error = selected(&[(PRINCIPAL, &late)]).unwrap_err();
            assert_eq!(error.category, FailureCategory::Invalid);
            assert!(format!("{error:?}").contains("XTSE0010"));
        }
    }
}

#[test]
fn selected_b30_attribute_substring_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:substring-sort","<r><n id='A' v='xb'/><n id='B' v='😀a'/><n id='C'/><n id='D' v='x'/><n id='E' v='ya'/></r>".as_bytes(),super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (key, order, expected) in [
            ("substring(@v,2,1)", "ascending", "C;D;B;E;A;"),
            ("substring(@v, 2, 1)", "descending", "A;B;E;C;D;"),
            ("substring(@v,2,0)", "ascending", "A;B;C;D;E;"),
            ("substring(@v,9,1)", "descending", "A;B;C;D;E;"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="{key}" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&compiled, &source, expected);
            for excluded in [
                "substring(@v,2)",
                "substring(@v,-1,1)",
                "substring(@v,1.5,1)",
                "substring(@v,$start,1)",
                "substring(v,2,1)",
                "substring(@p:v,2,1)",
                "substring(@v,2,1)+1",
            ] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace(
                            &format!("select=\"{key}\""),
                            &format!("select=\"{excluded}\"")
                        )
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported,
                    "{excluded}"
                );
            }
        }
    }
}

#[test]
fn selected_b30_numeric_child_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:numeric-child",b"<r xmlns:p='urn:p'><n id='A'><v>2</v><v>-9</v></n><n id='B'><v>bad</v></n><n id='C'><v>2</v></n><n id='D'><v>-1</v></n><n id='E'/><n id='F'><v/><v>3</v></n><n id='G'><p:v>1</p:v></n></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for key in ["v", "v[1]"] {
            for (order, expected) in [
                ("ascending", "B;E;F;G;D;A;C;"),
                ("descending", "A;C;D;B;E;F;G;"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="{key}" data-type="number" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                for excluded in ["p:v", "g/v", "v[2]", "*", "v+1"] {
                    assert_eq!(
                        selected(&[(
                            PRINCIPAL,
                            &style.replace(
                                &format!("select=\"{key}\""),
                                &format!("select=\"{excluded}\"")
                            )
                        )])
                        .unwrap_err()
                        .category,
                        FailureCategory::Unsupported,
                        "{excluded}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b30_three_sort_keys() {
    let source=Document::from_parsed(parse_document("urn:b30:three-keys",b"<r><n id='A' g='a' v='1' w='z'/><n id='B' g='a' v='1' w='a'/><n id='C' g='a' v='2' w='b'/><n id='D' g='b' v='0' w='a'/><n id='E' g='a' v='1' w='a'/><n id='F' g='a' v='1'/></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (primary, secondary, tertiary, expected) in [
            ("ascending", "descending", "ascending", "C;F;B;E;A;D;"),
            ("descending", "ascending", "descending", "D;A;B;E;F;C;"),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="@g" order="{primary}"/><xsl:sort select="@v" data-type="number" order="{secondary}"/><xsl:sort select="@w" order="{tertiary}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&compiled, &source, expected);
            let extra = style.replace(
                "<xsl:value-of select=\"@id\"/>",
                r#"<xsl:sort select="@id"/><xsl:sort select="@id"/><xsl:value-of select="@id"/>"#,
            );
            assert_eq!(
                selected(&[(PRINCIPAL, &extra)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b30_four_sort_keys() {
    let source=Document::from_parsed(parse_document("urn:b30:four-keys",b"<r><n id='A' a='a' b='b' c='c' d='z'/><n id='B' a='a' b='b' c='c' d='a'/><n id='C' a='a' b='b' c='d' d='a'/><n id='D' a='a' b='a' c='c' d='a'/><n id='E' a='b' b='b' c='c' d='a'/><n id='F' a='a' b='b' c='c' d='a'/></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (first, second, third, fourth, expected) in [
            (
                "ascending",
                "descending",
                "ascending",
                "ascending",
                "B;F;A;C;D;E;",
            ),
            (
                "descending",
                "ascending",
                "descending",
                "descending",
                "E;D;C;A;B;F;",
            ),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="@a" order="{first}"/><xsl:sort select="@b" order="{second}"/><xsl:sort select="@c" order="{third}"/><xsl:sort select="@d" order="{fourth}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            sort_controls(&compiled, &source, expected);
            let extra = style.replace(
                "<xsl:value-of select=\"@id\"/>",
                r#"<xsl:sort select="@id"/><xsl:value-of select="@id"/>"#,
            );
            assert_eq!(
                selected(&[(PRINCIPAL, &extra)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b30_explicit_english_text_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:english-sort",b"<r><n id='A'>b</n><n id='B'>A</n><n id='C'>a</n><n id='D'>B</n><n id='E'/><n id='F'>a</n></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            ("ascending", "E;C;F;B;A;D;"),
            ("descending", "D;A;B;C;F;E;"),
        ] {
            for lang in ["", r#"lang="en-US""#, r#"lang="en""#] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort {lang} order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                if lang == r#"lang="en-US""# {
                    for excluded in ["en-GB", "fr-CA", "{$lang}"] {
                        assert_eq!(
                            selected(&[(
                                PRINCIPAL,
                                &style.replace("lang=\"en-US\"", &format!("lang=\"{excluded}\""))
                            )])
                            .unwrap_err()
                            .category,
                            FailureCategory::Unsupported
                        );
                    }
                    let numeric =
                        style.replace("lang=\"en-US\"", r#"lang="{$lang}" data-type="number""#);
                    assert_eq!(
                        selected(&[(PRINCIPAL, &numeric)]).unwrap_err().category,
                        FailureCategory::Unsupported
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b30_static_case_order_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:case-order",b"<r><n id='A'>b</n><n id='B'>A</n><n id='C'>a</n><n id='D'>B</n><n id='E'/><n id='F'>a</n></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for lang in ["", r#"lang="en-US""#, r#"lang="en""#] {
            for (case, order, expected) in [
                ("upper-first", "ascending", "E;B;C;F;D;A;"),
                ("lower-first", "ascending", "E;C;F;B;A;D;"),
                ("upper-first", "descending", "A;D;C;F;B;E;"),
                ("lower-first", "descending", "D;A;B;C;F;E;"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort {lang} case-order="{case}" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
                let numeric = style.replace("<xsl:sort ", r#"<xsl:sort data-type="number" "#);
                assert_eq!(
                    selected(&[(PRINCIPAL, &numeric)]).unwrap_err().category,
                    FailureCategory::Unsupported
                );
                let dynamic =
                    style.replace(&format!("case-order=\"{case}\""), r#"case-order="{$case}""#);
                assert_eq!(
                    selected(&[(PRINCIPAL, &dynamic)]).unwrap_err().category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b30_numeric_language_hint_is_inert() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b30:numeric-lang",
            b"<r><n id='A'>2</n><n id='B'>bad</n><n id='C'>-1</n><n id='D'>2</n><n id='E'/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for lang in ["", r#"lang="fr-CA""#, r#"lang="en-US""#, r#"lang="sv""#] {
            for (order, expected) in [("ascending", "B;E;C;A;D;"), ("descending", "A;D;C;B;E;")] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort data-type="number" {lang} order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
            }
        }
    }
}

#[test]
fn selected_b30_child_wildcard_text_sort() {
    let source = Document::from_parsed(parse_document("urn:b30:wildcard-sort",
        b"<r><n id='A'>ignored<x>b</x><y>a</y></n><n id='B'><y>a</y><x>z</x></n><n id='C'/><n id='D'>text only</n><n id='E'><z>a</z></n></r>",
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [("ascending", "C;D;B;E;A;"), ("descending", "A;B;E;C;D;")] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="*" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            sort_controls(
                &selected(&[(PRINCIPAL, &style)]).unwrap(),
                &source,
                expected,
            );
            for key in ["*/x", "*[1]"] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace("select=\"*\"", &format!("select=\"{key}\""))
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported
                );
            }
            let numeric = style.replace("<xsl:sort ", r#"<xsl:sort data-type="number" "#);
            assert_eq!(
                selected(&[(PRINCIPAL, &numeric)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b30_child_attribute_text_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:child-attribute",b"<r><n id='A'><v a='b'/><v a='a'/></n><n id='B'><v/><v a='a'/></n><n id='C'/><n id='D'><v a=''/></n><n id='E'><v a='a'/></n></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [("ascending", "C;D;B;E;A;"), ("descending", "A;B;E;C;D;")] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="v/@a" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            sort_controls(
                &selected(&[(PRINCIPAL, &style)]).unwrap(),
                &source,
                expected,
            );
            for key in ["v/@p:a", "p:v/@a", "v[1]/@a", "g/v/@a", "v/@*"] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("v/@a", key))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("<xsl:sort ", r#"<xsl:sort data-type="number" "#)
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b30_qualified_child_text_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:qualified-sort",b"<r xmlns:q='urn:key' xmlns:t='urn:other'><n id='A'><v>a</v><q:v>b</q:v><q:v>a</q:v></n><n id='B'><t:v>z</t:v><q:v>a</q:v></n><n id='C'><v>z</v></n><n id='D'><q:v>a</q:v></n></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [("ascending", "C;B;D;A;"), ("descending", "A;B;D;C;")] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:wrong" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort xmlns:p="urn:key" select="p:v" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            sort_controls(
                &selected(&[(PRINCIPAL, &style)]).unwrap(),
                &source,
                expected,
            );
            for key in ["@p:v", "p:*", "p:v/x", "p:v[1]"] {
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace("select=\"p:v\"", &format!("select=\"{key}\""))
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported
                );
            }
            let missing = style
                .replace("xmlns:p=\"urn:wrong\"", "")
                .replace("xmlns:p=\"urn:key\"", "");
            assert!(selected(&[(PRINCIPAL, &missing)]).is_err());
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("<xsl:sort ", r#"<xsl:sort data-type="number" "#)
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b30_document_descendant_text_sort() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b30:root-sort",
            b"<r><key>z</key><n id='A'><key>z</key></n><n id='B'><key>a</key></n><n id='C'/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for order in ["ascending", "descending"] {
            for key in ["//key", "//missing"] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="{key}" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                sort_controls(
                    &selected(&[(PRINCIPAL, &style)]).unwrap(),
                    &source,
                    "A;B;C;",
                );
                for excluded in [".//key", "//key[1]", "//p:key", "//key/v"] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &style.replace(key, excluded))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported
                    );
                }
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace("<xsl:sort ", r#"<xsl:sort data-type="number" "#)
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_b30_ancestor_attribute_text_sort() {
    let source=Document::from_parsed(parse_document("urn:b30:ancestor-sort",b"<r><f a='b'><f a='a'><n id='A'/></f></f><f a='a'><n id='B'/></f><n id='C'/><f a='a'><n id='D'/></f></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [("ascending", "C;B;D;A;"), ("descending", "A;B;D;C;")] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//n"><xsl:sort select="ancestor::f/@a" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            sort_controls(
                &selected(&[(PRINCIPAL, &style)]).unwrap(),
                &source,
                expected,
            );
            for key in [
                "ancestor::f[1]/@a",
                "ancestor::p:f/@a",
                "ancestor::f/@p:a",
                "ancestor-or-self::f/@a",
                "ancestor::f/g/@a",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("ancestor::f/@a", key))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
            assert_eq!(
                selected(&[(
                    PRINCIPAL,
                    &style.replace("<xsl:sort ", r#"<xsl:sort data-type="number" "#)
                )])
                .unwrap_err()
                .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b30_literal_text_sort() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b30:literal-sort",
            b"<r><n id='B'/><n id='A'/><n id='C'/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for order in ["ascending", "descending"] {
            for literal in [
                "'constant'",
                "&quot;constant&quot;",
                "''",
                "'日本'",
                "'a:b'",
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n"><xsl:sort select="{literal}" order="{order}"/><xsl:value-of select="@id"/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                sort_controls(
                    &selected(&[(PRINCIPAL, &style)]).unwrap(),
                    &source,
                    "B;A;C;",
                );
                let secondary = style.replace(
                    "<xsl:value-of",
                    r#"<xsl:sort select="@id" order="descending"/><xsl:value-of"#,
                );
                sort_controls(
                    &selected(&[(PRINCIPAL, &secondary)]).unwrap(),
                    &source,
                    "C;B;A;",
                );
                for key in ["concat('a','b')", "$key", "v = 'a'"] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &style.replace(literal, key))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported
                    );
                }
                assert_eq!(
                    selected(&[(
                        PRINCIPAL,
                        &style.replace("<xsl:sort ", r#"<xsl:sort data-type="number" "#)
                    )])
                    .unwrap_err()
                    .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

#[test]
fn selected_paired_child_path_text_keys_in_dispatch() {
    let xml = "<r><n id='A'><p><k>b</k><k>a</k></p><s>2</s></n><n id='B'><p><k>b</k></p><s>1</s></n><n id='C'><p><k>b</k></p><s>1</s></n><n id='D'><p><k xmlns='urn:q'>z</k></p></n></r>";
    let source = Document::from_parsed(
        parse_document(
            "urn:b33:source",
            xml.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/n" mode="sorted"><xsl:sort select="p/k" order="descending"/><xsl:sort select="s" data-type="text"/></xsl:apply-templates></xsl:template><xsl:template match="n" mode="sorted"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        sort_controls(&compiled, &source, "B:1/4;C:2/4;A:3/4;D:4/4;");
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmStringValueNode, 1);
        assert!(
            execute(&compiled, &source, "cancel-key", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        for excluded in [
            style.replace("p/k", "p/k/t/u"),
            style.replace("p/k", "p/@k"),
            style.replace("data-type=\"text\"", "data-type=\"number\""),
            style.replace(
                "</xsl:apply-templates>",
                "<xsl:sort select='s'/></xsl:apply-templates>",
            ),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_attribute_then_child_text_sort_in_dispatch() {
    let xml = br#"<r>
        <n id="A" group="x"><key>a</key><key>z</key></n>
        <n id="B" group="x"><key>b</key></n>
        <n id="C" group="x"><key>b</key></n>
        <n id="D"><key>a</key></n>
        <n id="E" group="x"><key xmlns="urn:other">z</key></n>
        <n id="F" xmlns:q="urn:other" q:group="x"><key>y</key></n>
    </r>"#;
    let source = Document::from_parsed(
        parse_document(
            "urn:b33:dispatch-sort",
            xml,
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
            <xsl:output method="text"/>
            <xsl:template match="/"><xsl:apply-templates select="r/n" mode="sorted">
                <xsl:sort select="@group"/><xsl:sort select="key" data-type="text" order="descending"/>
            </xsl:apply-templates></xsl:template>
            <xsl:template match="n" mode="sorted"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
            </xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        sort_controls(&compiled, &source, "F:1/6;D:2/6;B:3/6;C:4/6;A:5/6;E:6/6;");
        for excluded in [
            style
                .replace("\"@group\"", "\"group\"")
                .replace("\"key\"", "\"@key\""),
            style.replace("\"key\"", "\"p/key\""),
            style.replace("\"text\" order", "\"number\" order"),
            style.replace("\"descending\"", "\"{@order}\""),
            style.replace(
                "</xsl:apply-templates>",
                "<xsl:sort select='key'/></xsl:apply-templates>",
            ),
            style.replace(
                "</xsl:apply-templates>",
                "<xsl:with-param name='p' select='1'/></xsl:apply-templates>",
            ),
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}
