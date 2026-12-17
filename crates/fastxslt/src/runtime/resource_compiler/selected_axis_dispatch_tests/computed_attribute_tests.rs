//! Static attribute namespace admission through the shared computed element.
use super::composition::input;
use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

fn sheet(attribute: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns="urn:default" version="1.0">
    <xsl:output omit-xml-declaration="yes"/>
    <xsl:template match="/"><xsl:element name="inner">{attribute}</xsl:element></xsl:template>
    </xsl:stylesheet>"#
    )
}

fn parity(xml: &str, expected: &str) {
    parity_with_bytes(xml, expected, "é水".len());
}

fn parity_with_bytes(xml: &str, expected: &str, bytes: usize) {
    let source = input("<r/>");
    let program = selected(&[(PRINCIPAL, xml)]).unwrap();
    let ordinary = compiler_program(xml, false);
    assert_eq!(
        execute(
            &ordinary,
            &source,
            "ordinary",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(&program, &source, "selected", &mut measured).unwrap(),
        expected
    );
    let used = measured.consumed(WorkDomain::ResultTextByte);
    assert_eq!(used, bytes);
    for domain in [
        WorkDomain::ResultNode,
        WorkDomain::ResultTextByte,
        WorkDomain::SerializedByte,
    ] {
        let total = measured.consumed(domain);
        assert!(total > 0);
        let mut limits = WorkLimits::unbounded();
        for limit in [total - 1, total] {
            match domain {
                WorkDomain::ResultNode => limits.result_nodes = limit,
                WorkDomain::ResultTextByte => limits.result_text_bytes = limit,
                WorkDomain::SerializedByte => limits.serialized_bytes = limit,
                _ => unreachable!(),
            }
            let result = execute(
                &program,
                &source,
                "limit",
                &mut InvocationControl::new(CancellationToken::new(), limits),
            );
            if limit == total {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        let mut cancel = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
        assert!(
            execute(&program, &source, "cancel", &mut cancel)
                .unwrap_err()
                .contains("FXCT0001")
        );
    }
    assert_eq!(
        execute(
            &program,
            &source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn unprefixed_attribute_needs_a_prefix_even_for_the_default_uri() {
    for uri in ["urn:default", "urn:other"] {
        let xml = sheet(&format!(
            r#"<xsl:attribute name="a" namespace="{uri}">é水</xsl:attribute>"#
        ));
        parity(
            &xml,
            &format!(r#"<inner xmlns="urn:default" xmlns:ns0="{uri}" ns0:a="é水"></inner>"#),
        );
    }
}

#[test]
fn namespaced_attribute_exclusions() {
    let attr = r#"<xsl:attribute name="a" namespace="urn:a">é水</xsl:attribute>"#;
    let xml = sheet(attr);
    for (old, new) in [
        ("urn:a", "{.}"),
        ("urn:a", "urn: a"),
        ("urn:a", "http://www.w3.org/2000/xmlns/"),
        ("urn:a", "http://www.w3.org/XML/1998/namespace"),
        ("é水", "<xsl:value-of select='.'/>"),
        ("<xsl:element ", "<xsl:element use-attribute-sets='s' "),
        ("<xsl:attribute ", "text<xsl:attribute "),
        (
            "</xsl:attribute>",
            "</xsl:attribute><xsl:attribute name='b'/>",
        ),
        ("urn:a", &"a".repeat(4097)),
    ] {
        let changed = xml.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{old}"
        );
    }
}

#[test]
fn explicit_attribute_namespace_overrides_lexical_binding() {
    for binding in ["", "xmlns:p='urn:wrong'", "xmlns:q='urn:right'"] {
        let xml = sheet(r#"<xsl:attribute name="p:a" namespace="urn:right">é水</xsl:attribute>"#)
            .replace("version=", &format!("{binding} version="));
        parity(
            &xml,
            r#"<inner xmlns="urn:default" xmlns:ns0="urn:right" ns0:a="é水"></inner>"#,
        );
    }
    for name in ["xml:a", "xmlns:a", "p:xmlns", "a:b:c", "p:{.}", ":a", "p:"] {
        let xml = sheet(&format!(
            r#"<xsl:attribute name="{name}" namespace="urn:right">é水</xsl:attribute>"#
        ));
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{name}"
        );
    }
}

#[test]
fn absent_override_resolves_at_the_attribute_instruction() {
    for local in ["", " xmlns:p='urn:local'"] {
        let xml = sheet(&format!(
            r#"<xsl:attribute name="p:a"{local}>é水</xsl:attribute>"#
        ))
        .replace("version=", "xmlns:p='urn:outer' version=");
        let uri = if local.is_empty() {
            "urn:outer"
        } else {
            "urn:local"
        };
        parity(
            &xml,
            &format!(r#"<inner xmlns="urn:default" xmlns:ns0="{uri}" ns0:a="é水"></inner>"#),
        );
    }
    for attrs in [
        "",
        "xmlns:p='urn:p' namespace=''",
        "xmlns:p='urn:p' select='.'",
    ] {
        let xml = sheet(&format!(
            r#"<xsl:attribute name="p:a" {attrs}>é水</xsl:attribute>"#
        ));
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{attrs}"
        );
    }
}

fn literal_sheet(attribute: &str) -> String {
    sheet(attribute)
        .replace(r#"<xsl:element name="inner">"#, "<inner>")
        .replace("</xsl:element>", "</inner>")
}

#[test]
fn literal_parent_attribute_uses_an_available_nondefault_binding() {
    let attr = r#"<xsl:attribute name="a" namespace="urn:right">é水</xsl:attribute>"#;
    for (extra, prefix) in [
        ("", "ns0"),
        ("xmlns:q='urn:right'", "q"),
        ("xmlns:q='urn:right' exclude-result-prefixes='q'", "ns0"),
    ] {
        let xml = literal_sheet(attr).replace("version=", &format!("{extra} version="));
        parity(
            &xml,
            &format!(
                r#"<inner xmlns="urn:default" xmlns:{prefix}="urn:right" {prefix}:a="é水"></inner>"#
            ),
        );
    }
    let xml = literal_sheet(attr);
    for (old, new) in [
        ("é水", ""),
        ("é水", "<xsl:value-of select='.'/>"),
        ("<inner>", "<inner id='x'>"),
        ("<inner>", "<inner>x"),
        ("</inner>", "<xsl:attribute name='b'/></inner>"),
        ("urn:right", "{.}"),
    ] {
        let changed = xml.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}

#[test]
fn literal_parent_prefixed_attribute_requires_explicit_uri() {
    let attr = r#"<xsl:attribute name="p:a" namespace="urn:right">é水</xsl:attribute>"#;
    parity(
        &literal_sheet(attr),
        r#"<inner xmlns="urn:default" xmlns:ns0="urn:right" ns0:a="é水"></inner>"#,
    );
    for excluded in [
        r#"<xsl:attribute name="p:a" xmlns:p="urn:local">é水</xsl:attribute>"#,
        r#"<xsl:attribute name="p:a" namespace="urn:right"/>"#,
        r#"<xsl:attribute name="p:a" namespace="">é水</xsl:attribute>"#,
        r#"<xsl:attribute name="xml:a" namespace="urn:right">é水</xsl:attribute>"#,
    ] {
        let xml = literal_sheet(excluded);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
    let prefixed = literal_sheet(attr)
        .replace("<inner>", "<e:inner xmlns:e='urn:e'>")
        .replace("</inner>", "</e:inner>");
    assert_eq!(
        selected(&[(PRINCIPAL, &prefixed)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn scoped_parent_binding_is_reused_or_avoided_during_attribute_fixup() {
    let xml = sheet(r#"<xsl:attribute name="a" namespace="urn:right">é水</xsl:attribute>"#)
        .replace(r#"name="inner""#, r#"name="p:inner" xmlns:p="urn:parent""#);
    parity(
        &xml,
        r#"<p:inner xmlns:p="urn:parent" xmlns:ns0="urn:right" ns0:a="é水"></p:inner>"#,
    );
    parity(
        &xml.replace("urn:right", "urn:parent"),
        r#"<p:inner xmlns:p="urn:parent" p:a="é水"></p:inner>"#,
    );
    parity(
        &xml.replace("p:inner", "ns0:inner")
            .replace("xmlns:p", "xmlns:ns0"),
        r#"<ns0:inner xmlns:ns0="urn:parent" xmlns:ns1="urn:right" ns1:a="é水"></ns0:inner>"#,
    );
    for (before, after) in [
        ("p:inner", "unbound:inner"),
        ("<xsl:element ", "<xsl:element namespace='urn:test' "),
        (r#"name="a""#, r#"name="p:a""#),
        ("é水", ""),
        ("é水", "<xsl:value-of select='.'/>"),
        ("</xsl:attribute>", "</xsl:attribute>tail"),
        ("1.0", "2.0"),
    ] {
        let changed = xml.replace(before, after);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{after}"
        );
    }
}

#[test]
fn implicit_xml_attributes_require_no_namespace_declaration() {
    for (name, value) in [
        ("xml:lang", "en-US"),
        ("xml:space", "default"),
        ("xml:space", "preserve"),
    ] {
        let xml = literal_sheet(&format!(
            r#"<xsl:attribute name="{name}">{value}</xsl:attribute>"#
        ));
        parity_with_bytes(
            &xml,
            &format!(r#"<inner xmlns="urn:default" {name}="{value}"></inner>"#),
            value.len(),
        );
    }
    for attr in [
        "<xsl:attribute name='xml:other'>x</xsl:attribute>",
        "<xsl:attribute name='xml:lang' namespace='urn:a'>x</xsl:attribute>",
        "<xsl:attribute name='xml:space'>other</xsl:attribute>",
        "<xsl:attribute name='xml:lang'/>",
        "<xsl:attribute name='xml:lang'><xsl:value-of select='.'/></xsl:attribute>",
    ] {
        let xml = literal_sheet(attr);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{attr}"
        );
    }
}

#[test]
fn plain_then_namespaced_attributes_preserve_order_and_bindings() {
    let first = r#"<xsl:attribute name="x">é</xsl:attribute>"#;
    let second = r#"<xsl:attribute name="y" namespace="urn:right">水</xsl:attribute>"#;
    let attrs = format!("{first}{second}");
    let computed = |body: &str| {
        sheet(body).replace(r#"name="inner""#, r#"name="p:inner" xmlns:p="urn:right""#)
    };
    parity(
        &literal_sheet(&attrs),
        r#"<inner xmlns="urn:default" xmlns:ns0="urn:right" x="é" ns0:y="水"></inner>"#,
    );
    parity(
        &computed(&attrs),
        r#"<p:inner xmlns:p="urn:right" x="é" p:y="水"></p:inner>"#,
    );
    parity(
        &computed(&attrs)
            .replace("p:inner", "ns0:inner")
            .replace("xmlns:p=\"urn:right\"", "xmlns:ns0=\"urn:left\""),
        r#"<ns0:inner xmlns:ns0="urn:left" xmlns:ns1="urn:right" x="é" ns1:y="水"></ns0:inner>"#,
    );
    for rejected in [
        format!("{second}{first}"),
        format!("{first}text{second}"),
        format!("{first}{second}{first}"),
        attrs.replace("é", ""),
        attrs.replace("水", ""),
        attrs.replace("é", "<xsl:value-of select='.'/>"),
        attrs.replace("\"y\"", "\"x\""),
        attrs.replace("\"y\"", "\"q:y\""),
    ] {
        for xml in [literal_sheet(&rejected), computed(&rejected)] {
            assert_eq!(
                selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{xml}"
            );
        }
    }
}
