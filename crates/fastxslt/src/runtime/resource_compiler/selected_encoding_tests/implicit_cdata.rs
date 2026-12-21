//! Effective method selection and CDATA eligibility.
use super::*;

fn ordinary(sheet: &str) -> StylesheetProgram {
    let style = Document::from_parsed(
        parse_document(
            PRINCIPAL,
            sheet.as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap()
}

fn render(compiled: &StylesheetProgram) -> String {
    let result = execute_program(
        compiled,
        &source(),
        "method",
        &mut InvocationControl::unbounded(),
    )
    .unwrap();
    String::from_utf8(
        serialize_xml_bytes(
            &result,
            &compiled.output,
            "bytes",
            65536,
            &mut InvocationControl::unbounded(),
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn b40_implicit_cdata_html_text_follows_effective_method() {
    for method in ["", "method='html'"] {
        let decl =
            format!("<xsl:output {method} indent='no' cdata-section-elements='script style p'/>");
        let sheet = output_stylesheet(
            "1.0",
            &decl,
            "<html><script>&lt;&amp;</script><style>&lt;&amp;</style><p>&lt;&amp;</p></html>",
        );
        assert_eq!(
            render(&ordinary(&sheet)),
            "<html><script><&</script><style><&</style><p>&lt;&amp;</p></html>"
        );
    }
}

#[test]
fn b40_implicit_cdata_leading_text_must_be_xml_whitespace() {
    for (lead, xml) in [("&#160;", true), ("&#x2003;", true), (" &#x9;", false)] {
        let sheet = output_stylesheet(
            "1.0",
            "<xsl:output indent='no'/>",
            &format!("<xsl:text>{lead}</xsl:text><html><br/></html>"),
        );
        let bytes = render(&ordinary(&sheet));
        assert_eq!(bytes.starts_with("<?xml"), xml, "{bytes}");
    }
}

#[test]
fn b40_implicit_cdata_keeps_xml_islands_and_explicit_xml() {
    let sheet = output_stylesheet(
        "1.0",
        "<xsl:output xmlns:m='urn:island' indent='no' cdata-section-elements='m:data'/>",
        "<html><data xmlns='urn:island'>&lt;&amp;</data></html>",
    );
    let bytes = render(&ordinary(&sheet));
    assert!(bytes.contains("<![CDATA[<&]]>"), "{bytes}");
    let sheet = output_stylesheet(
        "1.0",
        "<xsl:output method='xml' cdata-section-elements='script'/>",
        "<html><script>&lt;&amp;</script></html>",
    );
    assert!(render(&ordinary(&sheet)).ends_with("<html><script><![CDATA[<&]]></script></html>"));
}

#[test]
fn selected_b40_implicit_cdata_preserves_effective_method_and_limits() {
    for (target, body, expected) in [
        (
            "data",
            "<out><data>]]</data><data>]]&gt;</data></out>",
            r#"<?xml version="1.0" encoding="UTF-8"?><out><data><![CDATA[]]]]></data><data><![CDATA[]]]]><![CDATA[>]]></data></out>"#,
        ),
        (
            "script",
            "<html><script>&lt;&amp;</script></html>",
            "<html><script><&</script></html>",
        ),
        (
            "p",
            "<HTML><p>&lt;&amp;</p></HTML>",
            "<HTML><p>&lt;&amp;</p></HTML>",
        ),
    ] {
        let sheet = output_stylesheet(
            "1.0",
            &format!("<xsl:output cdata-section-elements='{target}'/>"),
            body,
        );
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        assert_eq!(compiled.output.method, None);
        assert_eq!(render(&ordinary(&sheet)), expected);
        let result = execute_program(
            &compiled,
            &source(),
            "method",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        let bytes = |limit, control: &mut InvocationControl| {
            serialize_xml_bytes(&result, &compiled.output, "bounded", limit, control)
        };
        assert_eq!(
            bytes(expected.len() - 1, &mut InvocationControl::unbounded())
                .unwrap_err()
                .code,
            "FXSR0002"
        );
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, 1);
        assert_eq!(
            bytes(expected.len(), &mut cancel).unwrap_err().code,
            "FXCT0001"
        );
        assert_eq!(
            bytes(expected.len(), &mut InvocationControl::unbounded()).unwrap(),
            expected.as_bytes()
        );
    }
}

#[test]
fn selected_b40_implicit_cdata_excludes_unproven_roots_and_merged_settings() {
    let decl = "<xsl:output cdata-section-elements='data'/>";
    for (extra, body) in [
        ("", "<html xmlns='http://www.w3.org/1999/xhtml'/>"),
        ("", "<xsl:copy-of select='.'/>"),
        ("", "<a/><b/>"),
        ("<xsl:output method='xml'/>", "<a/>"),
        ("<xsl:output encoding='UTF-8'/>", "<a/>"),
    ] {
        let xml = output_stylesheet("1.0", &format!("{decl}{extra}"), body);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for link in ["import", "include"] {
        let parent = output_stylesheet(
            "1.0",
            &format!("<xsl:{link} href='child.xsl'/>{decl}"),
            "<a/>",
        );
        let child = "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'><xsl:output method='html'/></xsl:stylesheet>";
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

#[test]
fn paired_output_uses_both_targets_in_either_order_and_forces_xml() {
    let implicit = "<xsl:output cdata-section-elements='a' encoding='UTF-8' indent='no'/>";
    let explicit = "<xsl:output method='xml' cdata-section-elements='b'/>";
    let body = "<html><a>é&lt;</a><p>&amp;</p><b>]]&gt;</b></html>";
    let expected = r#"<?xml version="1.0" encoding="UTF-8"?><html><a><![CDATA[é<]]></a><p>&amp;</p><b><![CDATA[]]]]><![CDATA[>]]></b></html>"#;
    for outputs in [
        format!("{implicit}{explicit}"),
        format!("{explicit}{implicit}"),
    ] {
        let sheet = output_stylesheet("1.0", &outputs, body);
        assert_eq!(render(&ordinary(&sheet)), expected);
        let compiled = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        assert_eq!(compiled.output.method.as_deref(), Some("xml"));
        assert_eq!(compiled.output.cdata_section_elements.len(), 2);
        let result = execute_program(
            &compiled,
            &source(),
            "pair",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        let bytes = |cap, control: &mut InvocationControl| {
            serialize_xml_bytes(&result, &compiled.output, "pair", cap, control)
        };
        let n = expected.len();
        assert_eq!(
            bytes(n - 1, &mut InvocationControl::unbounded())
                .unwrap_err()
                .code,
            "FXSR0002"
        );
        let mut cancel =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::SerializedByte, 3);
        assert_eq!(bytes(n, &mut cancel).unwrap_err().code, "FXCT0001");
        let mut control = InvocationControl::unbounded();
        assert_eq!(bytes(n, &mut control).unwrap(), expected.as_bytes());
        assert_eq!(control.consumed(WorkDomain::SerializedByte), n);
    }
}

#[test]
fn paired_output_requires_one_standalone_module_and_two_distinct_plain_names() {
    let implicit = "<xsl:output cdata-section-elements='a' encoding='UTF-8' indent='no'/>";
    let explicit = "<xsl:output method='xml' cdata-section-elements='b'/>";
    let sheet = output_stylesheet("1.0", &format!("{implicit}{explicit}"), "<out/>");
    for other in [
        sheet.replace(explicit, ""),
        sheet.replace("1.0", "2.0"),
        sheet.replace("UTF-8", "UTF-16"),
        sheet.replace("indent='no'", "indent='yes'"),
        sheet.replace("'b'", "'a'"),
        sheet.replace("'b'", "'語'"),
        sheet.replace("'b'", "'b' xmlns='urn:b'"),
        sheet.replace("'a'", "'a' xmlns='urn:a'"),
        sheet.replace("method='xml'", "method='html'"),
        sheet.replace("<out/>", "<out/><other/>"),
        sheet.replace(explicit, &format!("{explicit}<xsl:output indent='no'/>")),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
    for link in ["import", "include"] {
        let parent = output_stylesheet(
            "1.0",
            &format!("<xsl:{link} href='child.xsl'/>{implicit}"),
            "<out/>",
        );
        let child = format!(
            "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'>{explicit}</xsl:stylesheet>"
        );
        assert_eq!(
            selected(&[
                (PRINCIPAL, &parent),
                ("https://example.invalid/child.xsl", &child)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}
