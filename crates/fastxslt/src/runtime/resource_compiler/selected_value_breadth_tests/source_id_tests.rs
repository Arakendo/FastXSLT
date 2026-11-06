//! Selected-profile typed-ID value and iteration behavior.
use super::source_arithmetic::measured_controls;
use super::*;

fn typed_id_count_source() -> Document {
    use crate::xml::internal_subset::InternalSubsetLimits;
    use crate::xml::quick_xml_experiment::parse_document_controlled_with_internal_subset;
    let xml = br#"<!DOCTYPE r [<!ATTLIST a id ID #IMPLIED>]><r> <a id="a"/> <a id="b"/><a id="c"/><other id="untyped"/></r>"#;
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

#[test]
fn selected_b25_path_id_iteration() {
    use crate::xml::internal_subset::InternalSubsetLimits;
    use crate::xml::quick_xml_experiment::parse_document_controlled_with_internal_subset;
    let limits = super::super::super::super::XML_LIMITS;
    let xml = br#"<!DOCTYPE r [<!ATTLIST a id ID #IMPLIED>]><r list="c a c missing"> <a id="a"/><a id="b"/><a id="c"/><b>c b</b><b>a c</b><other id="untyped"/></r>"#;
    let input = Document::from_parsed(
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
    .unwrap();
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
