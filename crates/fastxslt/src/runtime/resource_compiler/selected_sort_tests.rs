//! Selected numeric sort integration and policy qualification.
use super::*;

#[path = "selected_sort_tests/child_name.rs"]
mod child_name;
#[path = "selected_sort_tests/controls.rs"]
mod controls;
#[path = "selected_sort_tests/key_lookup.rs"]
mod key_lookup;
#[path = "selected_sort_tests/localized.rs"]
mod localized;
#[path = "selected_sort_tests/position.rs"]
mod position;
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

#[test]
fn numeric_context_sort_ignores_static_case_order() {
    let source = Document::from_parsed(
        parse_document(
            "urn:numeric-case",
            b"<r><n>10</n><n>x</n><n>2</n><n>-0</n><n>02</n><n>0</n><n>X</n></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |sort: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n">{sort}<xsl:value-of select="."/>;</xsl:for-each></xsl:template></xsl:stylesheet>"#
            )
        };
        for (order, expected) in [
            ("ascending", "x;X;-0;0;2;02;10;"),
            ("descending", "10;2;02;-0;0;x;X;"),
        ] {
            for attrs in [
                "",
                "case-order='upper-first'",
                "select='.' case-order='lower-first'",
                "case-order='upper-first' lang='en'",
                "select='.' lang='fr' case-order='lower-first'",
            ] {
                let sort = format!("<xsl:sort data-type='number' order='{order}' {attrs}/>");
                sort_controls(
                    &selected(&[(PRINCIPAL, &sheet(&sort))]).unwrap(),
                    &source,
                    expected,
                );
            }
        }
        for sort in [
            "<xsl:sort data-type='number' case-order='{$v}'/>",
            "<xsl:sort data-type='number' case-order='other'/>",
            "<xsl:sort data-type='number' case-order='upper-first' lang='{$v}'/>",
            "<xsl:sort data-type='number' case-order='{$v}' lang='en'/>",
            "<xsl:sort data-type='number' case-order='upper-first' lang='fr'/><xsl:sort/>",
            "<xsl:sort data-type='number' case-order='upper-first' select='@n'/>",
            "<xsl:sort data-type='number' case-order='upper-first'/><xsl:sort/>",
            "<xsl:sort/><xsl:sort data-type='number' case-order='lower-first'/>",
        ] {
            let failure = selected(&[(PRINCIPAL, &sheet(sort))]).unwrap_err();
            assert_eq!(failure.category, FailureCategory::Unsupported, "{sort}");
            assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
        }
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
            for key in ["@p:v", "v/sub", "name(.)", "@*"] {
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
            // With a context key all five values are nonnumeric, including
            // the text node. Both orders must preserve their input order.
            let context = style.replace("select=\"@v\"", "select=\".\"");
            sort_controls(
                &selected(&[(PRINCIPAL, &context)]).unwrap(),
                &source,
                "T:1/5;A:2/5;B:3/5;C:4/5;D:5/5;",
            );
            for key in ["@p:*", "v[1]", "position()", "@v+1", "@*"] {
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
                    r#"<xsl:sort select="position()" data-type="number"/>"#,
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
                let numeric = selected(&[(PRINCIPAL, &numeric)]);
                // Every key converts to NaN. Static language and case hints
                // leave both directions in input order.
                sort_controls(&numeric.unwrap(), &source, "A;B;C;D;E;F;");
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
                    &style
                        .replace("v/@a", "g/v/@a")
                        .replace("<xsl:sort ", r#"<xsl:sort data-type="number" "#)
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

fn single_dispatch_sort(version: &str, attrs: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:apply-templates select="r/n" mode="sorted"><xsl:sort {attrs}/></xsl:apply-templates>|<xsl:value-of select="position()"/></xsl:template><xsl:template match="n" mode="sorted"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn selected_single_child_text_sort_in_dispatch() {
    let xml = br#"<r xmlns:p="urn:other"><n id="A"><key>2</key><key>0</key></n><n id="B"><key>10</key></n><n id="C"/><n id="D"><key>1<x>0</x></key></n><n id="E"><p:key>3</p:key></n></r>"#;
    let source = Document::from_parsed(
        parse_document("urn:b33:child-sort", xml, super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (attrs, expected) in [
            ("select='key'", "C:1/5;E:2/5;B:3/5;D:4/5;A:5/5;|1"),
            (
                "select='key' data-type='text' order='ascending'",
                "C:1/5;E:2/5;B:3/5;D:4/5;A:5/5;|1",
            ),
            (
                "select='key' order='descending'",
                "A:1/5;B:2/5;D:3/5;C:4/5;E:5/5;|1",
            ),
        ] {
            let compiled = selected(&[(PRINCIPAL, &single_dispatch_sort(version, attrs))]).unwrap();
            sort_controls(&compiled, &source, expected);
        }
    }
    let longest = "a".repeat(4096);
    let within = single_dispatch_sort("1.0", &format!("select='{longest}'"));
    assert!(selected(&[(PRINCIPAL, &within)]).is_ok());
    let overlong = format!("select='{longest}a'");
    for attrs in [
        overlong.as_str(),
        "select='key' data-type='number'",
        "select='q:key' xmlns:q='urn:q' data-type='number'",
        "select='&#x301;'",
        "select='key[1]'",
        "select='key/sub'",
        "select='*'",
        "select='key' lang='en'",
        "select='key' case-order='upper-first'",
        "select='key' order='{$order}'",
    ] {
        let error = selected(&[(PRINCIPAL, &single_dispatch_sort("1.0", attrs))]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{attrs}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

fn child_attribute_sort_source() -> Document {
    Document::from_parsed(parse_document(
        "urn:child-attribute-sort",
        br#"<r xmlns:q="urn:other"><n id="A"><k a="2"/><k a="0"/></n><n id="B"><k/><k a="10"/></n><n id="C"/><n id="D"><k a="10"/></n><n id="E"><k a="bad"/></n><n id="F"><q:k a="0"/><k q:a="0"/></n></r>"#,
        super::super::super::XML_LIMITS,
    ).unwrap()).unwrap()
}

#[test]
fn selected_iteration_numeric_child_attribute_sort() {
    let source = child_attribute_sort_source();
    let sheet = |sorts: &str| {
        format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/n">{sorts}<xsl:value-of select="@id"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        )
    };
    for key in ["k/@a", "child::k/@a"] {
        for (order, expected) in [("ascending", "CEFABD"), ("descending", "BDACEF")] {
            let sort = format!("<xsl:sort select='{key}' data-type='number' order='{order}'/>");
            let compiled = selected(&[(PRINCIPAL, &sheet(&sort))]).unwrap();
            sort_controls(&compiled, &source, expected);
        }
    }
    let sort = "<xsl:sort select='child::k/@a' data-type='number'/>";
    for sorts in [
        format!("{sort}<xsl:sort/>"),
        format!("<xsl:sort/>{sort}"),
        sort.replace("/>", " lang='en'/>"),
        sort.replace("child::", "descendant::"),
        sort.replace("k/@a", "k[1]/@a"),
    ] {
        let error = selected(&[(PRINCIPAL, &sheet(&sorts))]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{sorts}");
    }
}

#[test]
fn selected_qualified_child_dispatch_sort_resolves_on_sort_element() {
    let xml = br#"<r xmlns:q="urn:key" xmlns:p="urn:wrong"><n id="A"><q:k>b</q:k><q:k>a</q:k></n><n id="B"><q:k>a</q:k></n><n id="C"><k>z</k><p:k>z</p:k></n><n id="D"><q:k>a</q:k></n></r>"#;
    let source = Document::from_parsed(
        parse_document(
            "urn:qualified-dispatch",
            xml,
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (options, expected) in [
            ("", "C:1/4;B:2/4;D:3/4;A:4/4;|1"),
            (
                "data-type='text' order='descending'",
                "A:1/4;B:2/4;D:3/4;C:4/4;|1",
            ),
        ] {
            let style = single_dispatch_sort(
                version,
                &format!("xmlns:p='urn:key' select='p:k' {options}"),
            )
            .replace("<xsl:stylesheet ", "<xsl:stylesheet xmlns:p='urn:wrong' ");
            sort_controls(
                &selected(&[(PRINCIPAL, &style)]).unwrap(),
                &source,
                expected,
            );
        }
        let unbound = single_dispatch_sort(version, "select='p:k'");
        let failure = selected(&[(PRINCIPAL, &unbound)]).unwrap_err();
        assert_eq!(failure.code, "XPST0081");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn selected_qualified_child_dispatch_sort_bounds() {
    let key =
        |path: &str| single_dispatch_sort("1.0", &format!("xmlns:p='urn:key' select='{path}'"));
    let longest = format!("p:{}", "a".repeat(4094));
    assert!(selected(&[(PRINCIPAL, &key(&longest))]).is_ok());
    for path in [
        format!("{longest}a").as_str(),
        "p:&#xe9;",
        "&#xe9;:k",
        "p:*",
        "@p:k",
        "p:k[1]",
        "p:k/x",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &key(path))]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
    for style in [
        key("p:k").replace(
            "</xsl:apply-templates>",
            "<xsl:sort select='k'/></xsl:apply-templates>",
        ),
        key("p:k").replace("<xsl:sort ", "<xsl:sort lang='en' "),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_dispatch_sort_reads_the_first_child_attribute_key() {
    let source = child_attribute_sort_source();
    for version in ["1.0", "2.0", "3.0"] {
        for key in ["k/@a", "child::k/@a"] {
            for (options, expected) in [
                ("", "C:1/6;F:2/6;B:3/6;D:4/6;A:5/6;E:6/6;|1"),
                (
                    "data-type='text' order='descending'",
                    "E:1/6;A:2/6;B:3/6;D:4/6;C:5/6;F:6/6;|1",
                ),
                (
                    "data-type='number'",
                    "C:1/6;E:2/6;F:3/6;A:4/6;B:5/6;D:6/6;|1",
                ),
                (
                    "data-type='number' order='descending'",
                    "B:1/6;D:2/6;A:3/6;C:4/6;E:5/6;F:6/6;|1",
                ),
            ] {
                let style = single_dispatch_sort(version, &format!("select='{key}' {options}"));
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                sort_controls(&compiled, &source, expected);
            }
        }
    }
}

#[test]
fn selected_dispatch_child_attribute_sort_bounds() {
    for prefix in ["", "child::"] {
        let name = "a".repeat(4096 - prefix.len() - "/@a".len());
        let key = format!("{prefix}{name}/@a");
        let within = single_dispatch_sort("1.0", &format!("select='{key}'"));
        assert!(selected(&[(PRINCIPAL, &within)]).is_ok());
        let overlong = single_dispatch_sort("1.0", &format!("select='{key}b'"));
        assert_eq!(
            selected(&[(PRINCIPAL, &overlong)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for attrs in [
        "select='k/b/@a'",
        "select='k[1]/@a'",
        "select='child::*/@a'",
        "select='k/@*'",
        "select='descendant::k/@a'",
        "select='k/attribute::a'",
        "xmlns:q='urn:q' select='q:k/@a'",
        "xmlns:q='urn:q' select='k/@q:a'",
        "select='&#xe9;/@a'",
        "select='k/@&#xe9;'",
        "select='k/@a' order='{$order}'",
        "select='k/@a' lang='en'",
    ] {
        let style = single_dispatch_sort("1.0", attrs);
        let error = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported, "{attrs}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    let multi = single_dispatch_sort("1.0", "select='k/@a'").replace(
        "</xsl:apply-templates>",
        "<xsl:sort select='k/@a'/></xsl:apply-templates>",
    );
    assert_eq!(
        selected(&[(PRINCIPAL, &multi)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn qualified_numeric_dispatch_sort_uses_expanded_attribute_names() {
    let source = Document::from_parsed(parse_document(
        "urn:numeric-attribute",
        br#"<r xmlns:q="urn:key" xmlns:p="urn:other"><n id="A" q:k="10" p:k="1"/><n id="B" k="0" p:k="4"/><n id="C" q:k="2"/><n id="D" q:k="bad"/><n id="E" xmlns:t="urn:key" t:k="02"/></r>"#,
        super::super::super::XML_LIMITS,
    ).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            ("ascending", "B:1/5;D:2/5;C:3/5;E:4/5;A:5/5;|1"),
            ("descending", "A:1/5;C:2/5;E:3/5;B:4/5;D:5/5;|1"),
        ] {
            let style = single_dispatch_sort(
                version,
                &format!("xmlns:p='urn:key' select='@p:k' data-type='number' order='{order}'"),
            )
            .replace("<xsl:stylesheet ", "<xsl:stylesheet xmlns:p='urn:other' ");
            sort_controls(
                &selected(&[(PRINCIPAL, &style)]).unwrap(),
                &source,
                expected,
            );
        }
        let unbound = single_dispatch_sort(version, "select='@p:k' data-type='number'");
        let failure = selected(&[(PRINCIPAL, &unbound)]).unwrap_err();
        assert_eq!(failure.code, "XPST0081");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn qualified_numeric_dispatch_sort_is_a_single_bounded_attribute() {
    let sheet = |key: &str| {
        single_dispatch_sort(
            "1.0",
            &format!("xmlns:p='urn:key' select='{key}' data-type='number'"),
        )
    };
    let longest = format!("@p:{}", "a".repeat(4093));
    assert!(selected(&[(PRINCIPAL, &sheet(&longest))]).is_ok());
    for key in [
        format!("{longest}x").as_str(),
        "@p:&#xe9;",
        "@&#xe9;:k",
        "@p:*",
        "@p:k[1]",
        "a/@p:k",
        "@p:k/x",
        "@p:k|@k",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(key))]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{key}"
        );
    }
    for style in [
        sheet("@p:k").replace("data-type='number'", "data-type='text'"),
        sheet("@p:k").replace("data-type='number'", ""),
        sheet("@p:k").replace(
            "</xsl:apply-templates>",
            "<xsl:sort select='k'/></xsl:apply-templates>",
        ),
        sheet("@p:k").replace("<xsl:sort ", "<xsl:sort lang='en' "),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn numeric_attribute_sort_trims_only_xml_whitespace() {
    let source = Document::from_parsed(parse_document(
        "urn:numeric-whitespace",
        b"<r><n id='A' k='2'/><n id='B' k='&#xA0;8'/><n id='C' k='&#x9;3&#xD;&#xA; '/><n id='D' k='1&#x2003;'/><n id='E' k='bad'/></r>",
        super::super::super::XML_LIMITS,
    ).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            ("ascending", "B:1/5;D:2/5;E:3/5;A:4/5;C:5/5;|1"),
            ("descending", "C:1/5;A:2/5;B:3/5;D:4/5;E:5/5;|1"),
        ] {
            let style = single_dispatch_sort(
                version,
                &format!("select='@k' data-type='number' order='{order}'"),
            );
            sort_controls(
                &selected(&[(PRINCIPAL, &style)]).unwrap(),
                &source,
                expected,
            );
        }
    }
}

#[test]
fn dispatch_text_union_takes_first_in_document_order() {
    let source = Document::from_parsed(parse_document(
        "urn:dispatch-union",
        b"<r><n id='A'><p><name><k>b</k></name></p><name><k>a</k></name></n><n id='B'><name><k>a</k><k>z</k></name><p><name><k>z</k></name></p></n><n id='C'/><n id='D'><name><k>a</k></name></n></r>",
        super::super::super::XML_LIMITS,
    ).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for key in [
            "name/k | p/name/k",
            "p/name/k|name/k",
            "name/k&#x9;|&#xA;p/name/k",
        ] {
            for (options, expected) in [
                ("", "C:1/4;B:2/4;D:3/4;A:4/4;|1"),
                (
                    "data-type='text' order='descending'",
                    "A:1/4;B:2/4;D:3/4;C:4/4;|1",
                ),
            ] {
                let style = single_dispatch_sort(version, &format!("select='{key}' {options}"));
                sort_controls(
                    &selected(&[(PRINCIPAL, &style)]).unwrap(),
                    &source,
                    expected,
                );
            }
        }
        let repeated = single_dispatch_sort(version, "select='name/k|name/k'");
        sort_controls(
            &selected(&[(PRINCIPAL, &repeated)]).unwrap(),
            &source,
            "C:1/4;A:2/4;B:3/4;D:4/4;|1",
        );
    }
}

#[test]
fn dispatch_text_union_keeps_two_bounded_child_paths() {
    let style = |key: &str| single_dispatch_sort("1.0", &format!("select='{key}'"));
    let longest = format!("a|{}", "b".repeat(4094));
    assert!(selected(&[(PRINCIPAL, &style(&longest))]).is_ok());
    for path in [
        format!("{longest}b").as_str(),
        "|a",
        "a|",
        "a|b|c",
        "a|b/c/d/e",
        "a|@k",
        "a|p:k",
        "a|*",
        "a|k[1]",
        "a|//b",
        "a|&#xe9;",
        "a|&#xA0;b",
    ] {
        let failure = selected(&[(PRINCIPAL, &style(path))]).unwrap_err();
        assert_eq!(failure.category, FailureCategory::Unsupported, "{path}");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
    for sheet in [
        style("a|b").replace("<xsl:sort ", "<xsl:sort data-type='number' "),
        style("a|b").replace("<xsl:sort ", "<xsl:sort lang='en' "),
        style("a|b").replace(
            "</xsl:apply-templates>",
            "<xsl:sort select='k'/></xsl:apply-templates>",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn b34_dispatch_numeric_context_preserves_stable_ties_and_focus() {
    let source = Document::from_parsed(parse_document(
        "urn:dispatch-numbers",
        br#"<r><n id="a">1<x>0</x></n><n id="b">bad</n><n id="c">2</n><n id="d"/><n id="e"> 2.0 </n><n id="f">-1</n></r>"#,
        super::super::super::XML_LIMITS,
    ).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (order, expected) in [
            ("", "b:1/6;d:2/6;f:3/6;c:4/6;e:5/6;a:6/6;|1"),
            (
                "order='ascending'",
                "b:1/6;d:2/6;f:3/6;c:4/6;e:5/6;a:6/6;|1",
            ),
            (
                "order='descending'",
                "a:1/6;c:2/6;e:3/6;f:4/6;b:5/6;d:6/6;|1",
            ),
        ] {
            for key in ["", "select='.'"] {
                let xml =
                    single_dispatch_sort(version, &format!("{key} data-type='number' {order}"));
                sort_controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
            }
        }
        for attrs in [
            "lang='en'",
            "case-order='upper-first'",
            "order='{@order}'",
            "select='name'",
            "select='a|b'",
        ] {
            let xml = single_dispatch_sort(version, &format!("data-type='number' {attrs}"));
            assert_eq!(
                selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{attrs}"
            );
        }
        let multi = single_dispatch_sort(version, "data-type='number'").replace(
            "</xsl:apply-templates>",
            "<xsl:sort/></xsl:apply-templates>",
        );
        assert_eq!(
            selected(&[(PRINCIPAL, &multi)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

fn union_iteration_sheet(version: &str, selection: &str, sort: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{selection}">{sort}<xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:for-each>|<xsl:value-of select="position()"/></xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn b34_sorted_union_iteration_preserves_document_order_and_focus() {
    let source=Document::from_parsed(parse_document("urn:iteration-union",
        b"<r><a id='A'><b>2</b><d>0</d></a><c id='B'><d>10</d><b>1</b></c><c id='C'/><a id='D'><d>2</d></a></r>",
        super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, key, options, expected) in [
            (
                "r/c|r/a",
                "d|b",
                "data-type='number'",
                "C:1/4;A:2/4;D:3/4;B:4/4;|1",
            ),
            (
                "r/a | r/c",
                "b | d",
                "data-type='number' order='descending'",
                "B:1/4;A:2/4;D:3/4;C:4/4;|1",
            ),
            ("r/c|r/a", "d|b", "", "C:1/4;B:2/4;A:3/4;D:4/4;|1"),
            (
                "r/a|r/a",
                "d|d",
                "data-type='text' order='ascending'",
                "A:1/2;D:2/2;|1",
            ),
        ] {
            let sort = format!("<xsl:sort select='{key}' {options}/>");
            let xml = union_iteration_sheet(version, selection, &sort);
            sort_controls(&selected(&[(PRINCIPAL, &xml)]).unwrap(), &source, expected);
        }
    }
}

#[test]
fn b34_sorted_union_iteration_checks_placement_and_bounds() {
    let sort = "<xsl:sort select='b|d'/>";
    for content in ["<before/>", "<![CDATA[ visible ]]>"] {
        let xml = union_iteration_sheet("1.0", "r/a|r/c", &format!("{content}{sort}"));
        let err = selected(&[(PRINCIPAL, &xml)]).unwrap_err();
        assert_eq!(err.code, "XTSE0010");
        assert_eq!(err.category, FailureCategory::Invalid);
    }
    let valid = union_iteration_sheet(
        "1.0",
        "r/a|r/c",
        &format!("<![CDATA[  ]]><?p text?><!--comment-->{sort}"),
    );
    assert!(selected(&[(PRINCIPAL, &valid)]).is_ok());
    for (selection, key) in [
        ("r/a|r/c", ""),
        ("r/a|r/c", "<xsl:sort/>"),
        ("r/a|r/c", "<xsl:sort select='b|d' lang='en'/>"),
        ("r/a|r/c", "<xsl:sort select='b|d' order='{@o}'/>"),
        ("r/a|r/c", "<xsl:sort select='b|d'/><xsl:sort/>"),
        ("r/a|r/c", "<xsl:sort select='b|d|e'/>"),
        ("r/a|r/c", "<xsl:sort select='b|@d'/>"),
        ("r/a|r/c|r/e", sort),
        ("r/a|r/*", sort),
        ("r/a|r/c[1]", sort),
        ("r/a/b/c|r/c", sort),
        ("r/a", "<xsl:sort select='b|d' data-type='number'/>"),
    ] {
        let xml = union_iteration_sheet("1.0", selection, key);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{xml}"
        );
    }
}

fn rooted_children_sheet(version: &str, select: &str, sort: &str, dispatch: bool) -> String {
    let body = r#"<xsl:value-of select="."/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;"#;
    let instruction = if dispatch {
        format!(r#"<xsl:apply-templates select="{select}">{sort}</xsl:apply-templates>"#)
    } else {
        format!(r#"<xsl:for-each select="{select}">{sort}{body}</xsl:for-each>"#)
    };
    format!(
        r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:for-each select="r/e">{instruction}|<xsl:value-of select="name()"/></xsl:for-each></xsl:template>
        <xsl:template match="node()">{body}</xsl:template>
    </xsl:stylesheet>"#
    )
}

#[test]
fn rooted_children_include_all_direct_node_kinds_in_both_consumers() {
    let source = Document::from_parsed(
        parse_document(
            "urn:rooted-children",
            b"<r attr='ignored'>z<!--b--><e>c<inner>d</inner></e><?p a?></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for dispatch in [false, true] {
            for (path, sort, expected) in [
                ("/r/node()", "", "z:1/4;b:2/4;cd:3/4;a:4/4;|e"),
                (
                    "/r/node()",
                    r#"<xsl:sort select="." order="ascending"/>"#,
                    "a:1/4;b:2/4;cd:3/4;z:4/4;|e",
                ),
                ("/missing/node()", "", "|e"),
            ] {
                let xml = rooted_children_sheet(version, path, sort, dispatch);
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                if sort.is_empty() {
                    assert_eq!(
                        execute(
                            &compiled,
                            &source,
                            "unsorted",
                            &mut InvocationControl::unbounded()
                        )
                        .unwrap(),
                        expected
                    );
                } else {
                    sort_controls(&compiled, &source, expected);
                }
            }
        }
    }
}

#[test]
fn rooted_children_preserve_selection_bounds() {
    let name = "r".repeat(4096 - "/".len() - "/node()".len());
    for dispatch in [false, true] {
        let compile = |path: &str| {
            selected(&[(PRINCIPAL, &rooted_children_sheet("1.0", path, "", dispatch))])
        };
        assert!(compile(&format!("/{name}/node()")).is_ok());
        for path in [
            format!("/{name}a/node()").as_str(),
            "/r/e/node()",
            "/*/node()",
            "/p:r/node()",
            "/r/node()[1]",
            "/r/node()/e",
        ] {
            assert_eq!(
                compile(path).unwrap_err().category,
                FailureCategory::Unsupported,
                "{path}"
            );
        }
    }
}

#[test]
fn ancestor_existence_then_attribute_sorts_iteration_and_dispatch() {
    // The outer matching ancestor has string value "ba", the inner one "a".
    // Empty-valued attributes count, and a missing key sorts before "ab".
    let xml = br#"<r><g>b<k flag=""/><g>a<k flag="1"/><n id="A" rank="2"/><n id="B" rank="1"/><n id="C" rank="1"/></g></g><g>ab<k flag="1"/><n id="D"/></g><g>z<k/><n id="E"/></g></r>"#;
    let source = Document::from_parsed(
        parse_document("urn:ancestor-sort", xml, super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let keys =
        r#"<xsl:sort select="ancestor::*[k/@flag]" order="ascending"/><xsl:sort select="@rank"/>"#;
    for version in ["1.0", "2.0", "3.0"] {
        for action in [
            format!(
                r#"<xsl:for-each select="//n">{keys}<xsl:value-of select="@id"/></xsl:for-each>"#
            ),
            format!(r#"<xsl:apply-templates select="//n">{keys}</xsl:apply-templates>"#),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/">{action}</xsl:template><xsl:template match="n"><xsl:value-of select="@id"/></xsl:template></xsl:stylesheet>"#
            );
            sort_controls(&selected(&[(PRINCIPAL, &style)]).unwrap(), &source, "EDBCA");
            for changed in [
                style.replace("k/@flag", "k/m/@flag"),
                style.replace("k/@flag", "&#xe9;/@flag"),
                style.replace("@rank", "@&#xe9;"),
                style.replace("k/@flag", "k/@p:flag"),
                style.replace("k/@flag", "k"),
                style.replace("@rank", "@*"),
                style.replace("order=", "lang='en' order="),
                style.replace("order=", "data-type='number' order="),
                style.replace(keys, &format!("{keys}<xsl:sort/>")),
                style.replace(r#"<xsl:sort select="@rank"/>"#, ""),
            ] {
                let error = selected(&[(PRINCIPAL, &changed)]).unwrap_err();
                assert_eq!(error.category, FailureCategory::Unsupported);
                assert_eq!(error.location.unwrap().resource, PRINCIPAL);
            }
        }
    }
}

#[test]
fn unqualified_dispatch_sort_matches_unicode_child_names_exactly() {
    for name in ["日本", "é", "e\u{301}"] {
        let xml = format!(
            r#"<r xmlns:p="urn:other"><n id="A"><{name}>z</{name}><{name}>a</{name}></n><n id="B"><p:{name}>z</p:{name}></n><n id="C"><{name}>m</{name}></n><n id="D"><{name}>m</{name}></n></r>"#
        );
        let source = Document::from_parsed(
            parse_document(
                "urn:sort-unicode",
                xml.as_bytes(),
                super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        for version in ["1.0", "2.0", "3.0"] {
            let attrs = format!("select='{name}' data-type='text'");
            let sheet = single_dispatch_sort(version, &attrs);
            sort_controls(
                &selected(&[(PRINCIPAL, &sheet)]).unwrap(),
                &source,
                "B:1/4;C:2/4;D:3/4;A:4/4;|1",
            );
        }
    }
    let key = "é".repeat(2048);
    let within = single_dispatch_sort("1.0", &format!("select='{key}'"));
    assert!(selected(&[(PRINCIPAL, &within)]).is_ok());
    for attrs in [
        format!("select='{key}a'").as_str(),
        "select='日本' data-type='number'",
        "select='日本' lang='en'",
        "select='日本[1]'",
        "select='日本/sub'",
        "select='1日本'",
    ] {
        let sheet = single_dispatch_sort("1.0", attrs);
        let error = selected(&[(PRINCIPAL, &sheet)]).unwrap_err();
        assert_eq!(error.category, FailureCategory::Unsupported);
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}
