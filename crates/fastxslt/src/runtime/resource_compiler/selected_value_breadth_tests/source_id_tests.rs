//! Selected-profile typed-ID value, iteration and dispatch behavior.
use super::source_arithmetic::measured_controls;
use super::*;

fn typed_id_count_source() -> Document {
    typed_id_document(br#"<!DOCTYPE r [<!ATTLIST a id ID #IMPLIED>]><r> <a id="a"/> <a id="b"/><a id="c"/><other id="untyped"/></r>"#)
}

fn typed_id_document(xml: &[u8]) -> Document {
    use crate::xml::internal_subset::InternalSubsetLimits;
    use crate::xml::quick_xml_experiment::parse_document_controlled_with_internal_subset;
    let limits = super::super::super::super::XML_LIMITS;
    assert!(parse_document("urn:b24:ids", xml, limits).is_err());
    let parsed = parse_document_controlled_with_internal_subset(
        "urn:b24:ids",
        xml,
        limits,
        InternalSubsetLimits {
            declarations: 16,
            nesting_depth: 8,
            references: 100,
            replacement_bytes: 8192,
        },
        &mut InvocationControl::unbounded(),
    )
    .unwrap();
    Document::from_parsed(parsed).unwrap()
}

#[test]
fn selected_b24_literal_id_count() {
    let input = typed_id_count_source();
    let untyped = super::source_numbers::input("<r><a id='a'/><a id='b'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for focus in ["", "r/a"] {
                for (ids, expected) in [
                    ("a", "1"),
                    ("c a b a missing", "3"),
                    ("a&#x9;b&#xA;a", "2"),
                    ("missing", "0"),
                    ("", "0"),
                    ("untyped", "0"),
                    ("a&#xA0;b", "0"),
                ] {
                    let value = format!(r#"<xsl:value-of select="count(id('{ids}'))"/>"#);
                    let body = if focus.is_empty() {
                        value
                    } else {
                        format!(r#"<xsl:for-each select="{focus}">{value}</xsl:for-each>"#)
                    };
                    let xml = format!(
                        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
                    );
                    let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                    let expected = expected.repeat(if focus.is_empty() { 1 } else { 3 });
                    measured_controls(
                        &compiled,
                        &input,
                        &expected,
                        &[WorkDomain::XPathOperation, WorkDomain::ResultNode],
                    );
                }
            }
        }
        let compiled = program(version, "count(id('b a b'))").unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input,
                "typed",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "2"
        );
        assert_eq!(
            execute(
                &compiled,
                &untyped,
                "untyped",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "0"
        );
        assert_eq!(
            execute(
                &compiled,
                &input,
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "2"
        );
        for expression in [
            "count(id(r))",
            "count(id($v))",
            "count(id('a')/@id)",
            "count(id('a','b'))",
            "count(key('k','a')/a)",
            "count(fn:id('a'))",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b24_literal_id_attribute() {
    let input = typed_id_count_source();
    let untyped = super::source_numbers::input("<r><a id='a'/></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (expression, expected) in [
                ("id('c')/@id", "c"),
                ("id('c b a c')/@id", "a"),
                ("id('missing c')/@id", "c"),
                ("id('a')/@missing", ""),
                ("id('missing')/@id", ""),
                ("id('untyped')/@id", ""),
                ("id('')/@id", ""),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
                measured_controls(
                    &compiled,
                    &input,
                    expected,
                    if expected.is_empty() {
                        &[]
                    } else {
                        &[WorkDomain::XPathOperation, WorkDomain::ResultNode]
                    },
                );
            }
        }
        let compiled = program(version, "id('a')/@id").unwrap();
        assert_eq!(
            execute(
                &compiled,
                &untyped,
                "untyped",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            ""
        );
        assert_eq!(
            execute(
                &compiled,
                &input,
                "typed",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "a"
        );
        for domain in [
            WorkDomain::XPathOperation,
            WorkDomain::XPathNodeVisit,
            WorkDomain::XdmStringValueNode,
        ] {
            assert!(
                execute(
                    &compiled,
                    &input,
                    "cancel",
                    &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
        }
        assert_eq!(
            execute(
                &compiled,
                &input,
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "a"
        );
        for expression in [
            "id(r)/@id",
            "id($v)/@id",
            "id('a')/@*",
            "id('a')/@p:id",
            "id('a')/@id[1]",
            "id('a')/@id/x",
            "id('a')/a",
        ] {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b25_literal_id_iteration() {
    let input = typed_id_count_source();
    for version in ["1.0", "2.0", "3.0"] {
        for whitespace in ["", "<xsl:strip-space elements=\"*\"/>"] {
            for (selection, expected) in [
                ("id('c b a b missing')", "a1/3;b2/3;c3/3;"),
                ("id('missing untyped')", ""),
            ] {
                let xml = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/>{whitespace}<xsl:template match="/"><xsl:for-each select="{selection}"><xsl:value-of select="./@id"/><xsl:value-of select="position()"/><xsl:text>/</xsl:text><xsl:value-of select="last()"/><xsl:text>;</xsl:text></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap_or_else(|error| {
                    panic!("version={version}; whitespace={whitespace:?}; {error:?}")
                });
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "ids",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[
                            WorkDomain::XPathNodeVisit,
                            WorkDomain::XPathOperation,
                            WorkDomain::ResultNode,
                        ],
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b25_id_policy_and_exclusions() {
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |selection: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{selection}"><xsl:value-of select="./@id"/></xsl:for-each><xsl:text>!</xsl:text><xsl:value-of select="name()"/></xsl:template></xsl:stylesheet>"#
            )
        };
        let xml = sheet("id('c a')");
        let style = Document::from_parsed(
            parse_document(
                PRINCIPAL,
                xml.as_bytes(),
                super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        let ordinary = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style);
        if version == "1.0" {
            assert_eq!(
                execute(
                    &ordinary.unwrap(),
                    &typed_id_count_source(),
                    "ordinary",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "ac!"
            );
        } else {
            assert!(
                ordinary.is_err(),
                "ordinary modern admission must not widen"
            );
        }
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &typed_id_count_source(),
                "selected",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "ac!"
        );
        for selection in [
            "id(r)",
            "id($list)",
            "id('a')[1]",
            "id('a')/a",
            "key('k',@id)",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(selection))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{selection}"
            );
        }
    }
}

fn typed_id_path_source() -> Document {
    use crate::xml::internal_subset::InternalSubsetLimits;
    use crate::xml::quick_xml_experiment::parse_document_controlled_with_internal_subset;
    let limits = super::super::super::super::XML_LIMITS;
    let xml = br#"<!DOCTYPE r [<!ATTLIST a id ID #IMPLIED>]><r list="c a c missing"> <a id="a"/><a id="b"/><a id="c"/><b>c b</b><b>a c</b><other id="untyped"/></r>"#;
    Document::from_parsed(
        parse_document_controlled_with_internal_subset(
            "urn:b25:ids",
            xml,
            limits,
            InternalSubsetLimits {
                declarations: 16,
                nesting_depth: 8,
                references: 100,
                replacement_bytes: 8192,
            },
            &mut InvocationControl::unbounded(),
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn selected_b25_path_id_iteration() {
    let input = typed_id_path_source();
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("id(r/b)", "abc"),
                ("id(r/@list)", "ac"),
                ("id(r/missing)", ""),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/>{strip}<xsl:template match="/"><xsl:for-each select="{selection}"><xsl:value-of select="./@id"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "path-ids",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[
                            WorkDomain::XPathNodeVisit,
                            WorkDomain::XPathOperation,
                            WorkDomain::ResultNode,
                        ],
                    );
                }
                for excluded in [
                    "id(r)",
                    "id($v)",
                    "id(r/b/c)",
                    "id(/r/b)",
                    "id(r/*)",
                    "id(r/p:b)",
                    "id(r/b)[1]",
                    "id(r/b)/a",
                ] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &style.replace(selection, excluded))])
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
fn selected_id_dispatch_obeys_processor_policy_and_typed_document_order() {
    let input = typed_id_path_source();
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |path: &str, attrs: &str, body: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
            <xsl:output method="text"/><xsl:strip-space elements="*"/>
            <xsl:template match="/">[<xsl:apply-templates select="{path}" {attrs}>{body}</xsl:apply-templates>]</xsl:template>
            <xsl:template match="*"><xsl:value-of select="./@id"/><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template></xsl:stylesheet>"#
            )
        };
        for (path, expected) in [
            ("id('c a c missing untyped')", "[a1/2;c2/2;]"),
            ("id(r/b)", "[a1/3;b2/3;c3/3;]"),
            ("id(r/@list)", "[a1/2;c2/2;]"),
            ("id('untyped')", "[]"),
        ] {
            let xml = sheet(path, "", "");
            let program = selected(&[(PRINCIPAL, &xml)]).unwrap();
            if expected != "[]" {
                measured_controls(
                    &program,
                    &input,
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XPathOperation,
                        WorkDomain::ResultNode,
                    ],
                );
                assert!(
                    execute(
                        &program,
                        &input,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathOperation, 0)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
            }
            assert_eq!(
                execute(
                    &program,
                    &input,
                    "reuse",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            let style = Document::from_parsed(
                parse_document(
                    PRINCIPAL,
                    xml.as_bytes(),
                    super::super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            let ordinary = crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style);
            assert_eq!(ordinary.is_ok(), version == "1.0");
        }
        for (path, attrs, body) in [
            ("id($v)", "", ""),
            ("id(r/b/c)", "", ""),
            ("id('a')[1]", "", ""),
            ("id(r/b)", "mode='m'", ""),
            ("id('a')", "", "<xsl:sort/>"),
            ("id('a')", "", "<xsl:with-param name='p' select='1'/>"),
            (&format!("id('{}')", "a".repeat(4091)), "", ""),
        ] {
            let xml = sheet(path, attrs, body);
            assert_eq!(
                selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
                FailureCategory::Unsupported
            );
        }
    }
}

fn id_match_sheet(pattern: &str) -> Result<StylesheetProgram, ExecutionFailure> {
    let sheet = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/><xsl:strip-space elements="*"/>
        <xsl:template match="{pattern}">[<xsl:value-of select="@id"/>]</xsl:template>
        <xsl:template match="text()"/>
    </xsl:stylesheet>"#
    );
    selected(&[(PRINCIPAL, &sheet)])
}

#[test]
fn selected_b35_literal_id_match_is_document_scoped() {
    let typed = typed_id_count_source();
    let untyped = super::source_numbers::input(
        "<r> <a id='a'/> <a id='b'/><a id='c'/><other id='untyped'/></r>",
    );
    for (pattern, expected) in [
        ("id('b')", "[b]"),
        ("id('c a a missing untyped')", "[a][c]"),
    ] {
        let program = id_match_sheet(pattern).unwrap();
        measured_controls(
            &program,
            &typed,
            expected,
            &[WorkDomain::XPathOperation, WorkDomain::ResultNode],
        );
        for (source, result) in [(&untyped, ""), (&typed, expected)] {
            assert_eq!(
                execute(
                    &program,
                    source,
                    "repeat",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                result
            );
        }
    }
    for pattern in [
        "id('b')|a",
        "id('a')/b",
        &format!("id('{}')", "x".repeat(4091)),
    ] {
        assert_eq!(
            id_match_sheet(pattern).unwrap_err().category,
            FailureCategory::Unsupported,
            "{pattern}"
        );
    }
}

#[test]
fn selected_b35_literal_id_child_path_matches_only_at_requested_depth() {
    let source=typed_id_document(br#"<!DOCTYPE r [<!ATTLIST g id ID #IMPLIED>]><r xmlns:p="urn:p"><g id="a"><x><v id="two"/><p:v id="ns"/><x><v id="three"/></x></x></g><g id="b"><x><v id="other"/></x></g></r>"#);
    for (pattern, expected) in [
        ("id('a a')/x/v", "[two]"),
        ("id('a')/x/x/v", "[three]"),
        ("id('b a')/x/v", "[two][other]"),
    ] {
        let program = id_match_sheet(pattern).unwrap();
        measured_controls(
            &program,
            &source,
            expected,
            &[
                WorkDomain::XPathOperation,
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultNode,
            ],
        );
    }
    for pattern in [
        "id('a')/x/*",
        "id('a')/x/v[1]",
        "id('a')/x/x/x/v",
        "id('a')//v[1]",
        "id('a')//x/v",
        "id('a')//*",
        "id('a')//v|a",
        "id('a')/x/v|v",
    ] {
        assert_eq!(
            id_match_sheet(pattern).unwrap_err().category,
            FailureCategory::Unsupported,
            "{pattern}"
        );
    }
}

#[test]
fn selected_b36_id_descendant_is_relative_to_each_typed_owner() {
    let source=typed_id_document(br#"<!DOCTYPE r [<!ATTLIST g id ID #IMPLIED>]><r xmlns:p="urn:p"><v id="outside"/><g id="a"><v id="direct"/><x><?v skip?><p:v id="wrong"/><v id="deep"/></x></g><g id="b"><v id="other"/></g></r>"#);
    for (pattern, expected) in [
        ("id('a')//v", "[direct][deep]"),
        ("id('b a b')//v", "[direct][deep][other]"),
    ] {
        let program = id_match_sheet(pattern).unwrap();
        measured_controls(
            &program,
            &source,
            expected,
            &[
                WorkDomain::XPathOperation,
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultNode,
            ],
        );
    }
}

#[test]
fn selected_b36_id_text_pattern_uses_typed_owner_and_requested_depth() {
    let typed=typed_id_document(br#"<!DOCTYPE r [<!ATTLIST g id ID #IMPLIED>]><r>outside<g id="a">A<x>B</x><!--skip-->C</g><g id="b">other</g></r>"#);
    let plain = super::source_numbers::input("<r><g id='a'>wrong</g></r>");
    for (pattern, expected) in [("id('a')/text()", "AC"), ("id('a')//text()", "ABC")] {
        let sheet = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/>
        <xsl:template match="{pattern}"><xsl:value-of select="."/></xsl:template>
        <xsl:template match="text()"/>
        </xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        measured_controls(
            &program,
            &typed,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
        assert_eq!(
            execute(
                &program,
                &plain,
                "untyped",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            ""
        );
    }
    for pattern in ["id('a')/text()[1]", "id('a')//text()|v", "id('a')/v/text()"] {
        assert_eq!(
            id_match_sheet(pattern).unwrap_err().category,
            FailureCategory::Unsupported,
            "{pattern}"
        );
    }
}

fn id_dispatch_sheet(
    version: &str,
    select: &str,
    extra: &str,
    children: &str,
) -> Result<StylesheetProgram, ExecutionFailure> {
    let xml = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="text"/>
        <xsl:template match="/"><xsl:apply-templates select="{select}" {extra}>{children}</xsl:apply-templates></xsl:template>
        <xsl:template match="*"><xsl:value-of select="@id"/>:<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>;</xsl:template>
    </xsl:stylesheet>"#
    );
    selected(&[(PRINCIPAL, &xml)])
}

#[test]
fn selected_b36_id_dispatch_named_children() {
    let source=typed_id_document(br#"<!DOCTYPE r [<!ATTLIST g id ID #IMPLIED>]><r xmlns:p="urn:p"><g id="a"><v id="one"/><p:v id="wrong"/><x><v id="two"/><x><v id="three"/></x></x></g><g id="b"><v id="other"/></g></r>"#);
    for version in ["1.0", "2.0", "3.0"] {
        for (path, expected) in [
            ("id('b a b')/v", "one:1/2;other:2/2;"),
            ("id('a')/x/v", "two:1/1;"),
            ("id('a')/x/x/v", "three:1/1;"),
        ] {
            let program = id_dispatch_sheet(version, path, "", "").unwrap();
            measured_controls(
                &program,
                &source,
                expected,
                &[
                    WorkDomain::XPathOperation,
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::ResultNode,
                ],
            );
        }
        for (select, extra, body) in [
            ("id('a')/x/x/x/v", "", ""),
            ("id('a')//v", "", ""),
            ("id('a')/@id", "", ""),
            ("id('a')/x[1]", "", ""),
            ("id(r/g)/v", "", ""),
            ("id('a')/v | id('b')/v", "", ""),
            ("id('a')/v", "mode='m'", ""),
            ("id('a')/v", "", "<xsl:sort/>"),
        ] {
            assert_eq!(
                id_dispatch_sheet(version, select, extra, body)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{select}"
            );
        }
    }
}

#[test]
fn selected_b36_literal_id_dispatch_union() {
    let source=typed_id_document(br#"<!DOCTYPE r [<!ATTLIST g id ID #IMPLIED><!ATTLIST v id ID #IMPLIED>]><r><g id="a"><v id="first"/></g><g id="b"><v id="second"/></g></r>"#);
    for version in ["1.0", "2.0", "3.0"] {
        for path in [
            "id('b')/v | id('first') | id('a')/v",
            "id('nothing|else')|id('b')/v|id('a')/v",
        ] {
            let program = id_dispatch_sheet(version, path, "", "").unwrap();
            measured_controls(
                &program,
                &source,
                "first:1/2;second:2/2;",
                &[
                    WorkDomain::XPathOperation,
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::ResultNode,
                ],
            );
        }
        let union = "id('a')/v | id('second') | id('b')/v";
        for (path, extra, children) in [
            ("id('a')/v|id('b')/v", "", ""),
            ("id('a')/v|id('b')/v|id('a')/v|id('b')/v", "", ""),
            ("id('a')/x/v|id('b')/v|id('first')", "", ""),
            ("id('a')/v|id(r/@id)|id('first')", "", ""),
            ("id('a')/v|key('x','y')|id('first')", "", ""),
            (union, "mode='m'", ""),
            (union, "", "<xsl:sort/>"),
        ] {
            assert_eq!(
                id_dispatch_sheet(version, path, extra, children)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{path}"
            );
        }
    }
}

#[test]
fn selected_id_child_attribute_threshold_is_typed_and_relative() {
    let source = typed_id_document(
        br#"<!DOCTYPE r [<!ATTLIST g id ID #IMPLIED>]><r xmlns:p="urn:p">
        <g id="a"><v id="eq" size="17"/><v id="one" size="&#x9;17.5 "/>
        <p:v id="ns" size="21"/><v id="wrong" p:size="22"/>
        <x><v id="nested" size="40"/></x><v id="bad" size="&#xA0;18"/>
        <v id="empty"/><v id="nan" size="none"/></g>
        <g id="b"><v id="two" size="19"/></g></r>"#,
    );
    let untyped = super::source_numbers::input("<r><g id='a'><v id='wrong' size='20'/></g></r>");
    for (pattern, expected) in [
        ("id('b a a')/v[@size &gt; 17]", "[one][two]"),
        ("id('a')/*[@size&gt;17]", "[one][ns]"),
    ] {
        let program = id_match_sheet(pattern).unwrap();
        measured_controls(
            &program,
            &source,
            expected,
            &[
                WorkDomain::XPathOperation,
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultNode,
            ],
        );
        assert_eq!(
            execute(
                &program,
                &untyped,
                "untyped",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            ""
        );
    }
    for pattern in [
        "id('a')//v[@size > 17]",
        "id('a')/v[@size >= 17]",
        "id('a')/v[@size > +17]",
        "id('a')/v[@size > 17][1]",
        "id('a')/v[@size > 17]|x",
        "id('a')/x/v[@size > 17]",
    ] {
        assert_eq!(
            id_match_sheet(pattern).unwrap_err().category,
            FailureCategory::Unsupported,
            "{pattern}"
        );
    }
}

#[test]
fn selected_named_attribute_threshold_preserves_id_and_name_priority() {
    let source=typed_id_document(br#"<!DOCTYPE r [<!ATTLIST g id ID #IMPLIED>]><r xmlns:p="urn:p"><g id="a"><v n="19"/></g><g><v n="&#x9;17.5"/><v n="17"/><v n="&#xA0;18"/><v p:n="19"/><v/><p:v n="22"/></g></r>"#);
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="id('a')/*[@n > 17]" priority="2">I</xsl:template>
    <xsl:template match="v[@n > 17]">T</xsl:template>
    <xsl:template match="v">N</xsl:template>
    </xsl:stylesheet>"#;
    let program = selected(&[(PRINCIPAL, sheet)]).unwrap();
    measured_controls(
        &program,
        &source,
        "ITNNNN",
        &[
            WorkDomain::XPathNodeVisit,
            WorkDomain::XdmStringValueNode,
            WorkDomain::ResultNode,
        ],
    );
    for pattern in [
        "v[@n > +17]",
        "v[@n > -1]",
        "v[@n &lt; 17]",
        "v[17 &lt; @n]",
        "v[@n > 17]|x",
        "*[@n > 17]",
        "v[@n > 17][1]",
    ] {
        assert_eq!(
            id_match_sheet(pattern).unwrap_err().category,
            FailureCategory::Unsupported,
            "{pattern}"
        );
    }
}

#[test]
fn selected_b40_global_id_list_requires_a_literal_and_preserves_typed_order() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/><xsl:variable name="ids" select="'c&#x9;a&#xA;c missing untyped'"/>
        <xsl:template match="/"><xsl:for-each select="id($ids)"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="./@id"/>;</xsl:for-each></xsl:template>
    </xsl:stylesheet>"#;
    let source = typed_id_count_source();
    let untyped = super::source_numbers::input("<r><a id='a'/><a id='c'/></r>");
    let style = super::source_numbers::input(sheet);
    for program in [
        compile_stylesheet(&style).unwrap(),
        selected(&[(PRINCIPAL, sheet)]).unwrap(),
    ] {
        measured_controls(
            &program,
            &source,
            "1/2:a;2/2:c;",
            &[WorkDomain::XPathOperation, WorkDomain::ResultNode],
        );
        measured_controls(&program, &untyped, "", &[WorkDomain::XPathOperation]);
    }
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("xsl:variable", "xsl:param"),
        sheet.replace("'c&#x9;a&#xA;c missing untyped'", "10"),
        sheet.replace("id($ids)", "id($other)"),
        sheet.replace(
            "<xsl:for-each",
            r#"<xsl:variable name="ids" select="r/a"/><xsl:for-each"#,
        ),
        sheet.replace("id($ids)", "id($ids)/@id"),
        sheet.replace(r#"id($ids)">"#, r#"id($ids)"><xsl:sort select="."/>"#),
        sheet.replace(
            "<xsl:template",
            r#"<xsl:variable name="other" select="'b'"/><xsl:template"#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
    for link in ["import", "include"] {
        let parent = sheet.replace(
            "<xsl:output",
            &format!("<xsl:{link} href='child.xsl'/><xsl:output"),
        );
        let child = "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'><xsl:output method='text'/></xsl:stylesheet>";
        assert_eq!(
            selected(&[
                (PRINCIPAL, &parent),
                ("https://example.invalid/child.xsl", child)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}
