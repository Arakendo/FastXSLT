use super::*;

#[test]
fn selected_b27_child_name_prefix_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <foo id='A'/><foundnode id='B'><fsub id='G'/></foundnode><f id='C'/><Foo id='D'/><p:foo id='E'/><éclair id='F'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("*[starts-with(name(.),'f')]", "1/3:A;2/3:B;3/3:C;!r"),
                ("*[starts-with(name(),'fo')]", "1/2:A;2/2:B;!r"),
                ("*[starts-with(name(.),'F')]", "1/1:D;!r"),
                ("*[starts-with(name(.),'p:')]", "1/1:E;!r"),
                ("*[starts-with(name(.),'é')]", "1/1:F;!r"),
                (
                    "*[starts-with(name(.),'')]",
                    "1/6:A;2/6:B;3/6:C;4/6:D;5/6:E;6/6:F;!r",
                ),
                ("*[starts-with(name(.),'absent')]", "!r"),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[
                        WorkDomain::XPathOperation,
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::ResultNode,
                    ],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "active-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathOperation, 1)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
            for selection in [
                "descendant::*[starts-with(name(.),'f')]",
                "foo[starts-with(name(.),'f')]",
                "*[starts-with(local-name(.),'f')]",
                "*[starts-with(name(.),$v)]",
                "*[starts-with(name(.),'f') or @x]",
                "*[starts-with(name(.),'f')]/b",
                "*[contains(name(.),'f')]",
            ] {
                assert_eq!(
                    iteration_program(version, strip, selection)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}

#[test]
fn selected_b27_descendant_name_length_iteration() {
    let source = super::super::super::source_numbers::input(
        "<r xmlns:p='urn:p'> <foo id='A'/><foundnode id='B'><fsub id='G'/><é id='H'/></foundnode><f id='C'/><Foo id='D'/><p:foo id='E'/><éclair id='F'/></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (selection, expected) in [
                ("descendant::*[string-length(name(.))=1]", "1/2:H;2/2:C;!r"),
                ("descendant::*[string-length(name())=3]", "1/2:A;2/2:D;!r"),
                ("descendant::*[string-length(name(.))=4]", "1/1:G;!r"),
                ("descendant::*[string-length(name(.))=5]", "1/1:E;!r"),
                ("descendant::*[string-length(name(.))=6]", "1/1:F;!r"),
                ("descendant::*[string-length(name(.))=0]", "!r"),
                ("descendant::*[string-length(name(.))=128]", "!r"),
            ] {
                let compiled = iteration_program(version, strip, selection).unwrap();
                super::super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[
                        WorkDomain::XPathOperation,
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::ResultNode,
                    ],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "active-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathOperation, 1)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
            for selection in [
                "*[string-length(name(.))=1]",
                "descendant::foo[string-length(name(.))=1]",
                "descendant::*[string-length(local-name(.))=1]",
                "descendant::*[string-length(name(.))=$v]",
                "descendant::*[string-length(name(.))=1 or @x]",
                "descendant::*[string-length(name(.))=1]/b",
                "descendant::*[string-length(name(.))>1]",
                "descendant::*[1=string-length(name(.))]",
                "descendant::*[string-length(name(.))=129]",
                "descendant::*[string-length(name(.))=+1]",
                "descendant::*[string-length(name(.))=1.0]",
            ] {
                assert_eq!(
                    iteration_program(version, strip, selection)
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}

#[test]
fn selected_b28_wildcard_attribute_name_value() {
    let program = |version: &str, strip: &str, expression: &str| {
        selected(&[(
            PRINCIPAL,
            &format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r">!<xsl:value-of select="{expression}"/>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            ),
        )])
    };
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let compiled = program(version, strip, "name(@*)").unwrap();
            for (xml, expected) in [
                ("<r/>", "!|r"),
                ("<r xmlns:p='urn:p'/>", "!|r"),
                ("<r id=''/>", "!id|r"),
                ("<r xmlns:p='urn:p' p:id='value'/>", "!p:id|r"),
                ("<r xml:lang='en'/>", "!xml:lang|r"),
                ("<r é='value'/>", "!é|r"),
                ("<r z='first' a='second'/>", "!z|r"),
                ("<r a='first' z='second'/>", "!a|r"),
            ] {
                let source = super::super::super::source_numbers::input(xml);
                super::super::super::source_arithmetic::measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 1)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &source,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
            for expression in [
                "local-name(@*)",
                "namespace-uri(@*)",
                "name(@*[1])",
                "name(@* | *)",
            ] {
                assert_eq!(
                    program(version, strip, expression).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expression}"
                );
            }
        }
    }
}
