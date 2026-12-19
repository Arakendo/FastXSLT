use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::{ResultNode, execute_program};

fn sheet(version: &str, attrs: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:example" exclude-result-prefixes="p">
    <xsl:output method="xml" omit-xml-declaration="yes"/>
    <xsl:template match="/"><out {attrs}/></xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn qualified_literals_keep_required_bindings_and_charge_each_value() {
    let source = Document::from_parsed(
        parse_document("urn:source", b"<doc/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let style = sheet("1.0", r#"xml:lang="en-US" id="plain" p:id="雪""#);
    for profile in [true, false] {
        let program = compiler_program(&style, profile);
        let bytes = "en-USplain雪".len();
        let limited = |result_text_bytes| {
            InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    result_text_bytes,
                    ..WorkLimits::unbounded()
                },
            )
        };
        let run = |control: &mut InvocationControl| {
            execute_program(&program, &source, "qualified", control)
        };
        let error = run(&mut limited(bytes - 1)).unwrap_err();
        assert_eq!(error.code, "FXCT0002");
        assert_eq!(error.work_domain, Some(WorkDomain::ResultTextByte));
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 1);
        assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
        let mut exact = limited(bytes);
        let tree = run(&mut exact).unwrap();
        assert_eq!(exact.consumed(WorkDomain::ResultTextByte), bytes);
        let [ResultNode::Element { attributes, .. }] = tree.children.as_slice() else {
            panic!("expected out")
        };
        assert_eq!(attributes.len(), 3);
        for (uri, local, value) in [
            (
                Some("http://www.w3.org/XML/1998/namespace"),
                "lang",
                "en-US",
            ),
            (None, "id", "plain"),
            (Some("urn:example"), "id", "雪"),
        ] {
            assert!(attributes.iter().any(|a| a.name.namespace.as_deref() == uri
                && a.name.local == local
                && a.value == value));
        }
        let xml = execute_compiled_stylesheet_for_test(&program, &source, "serialized").unwrap();
        for required in [
            r#"xmlns:p="urn:example""#,
            r#"p:id="雪""#,
            r#"xml:lang="en-US""#,
        ] {
            assert!(xml.contains(required), "{xml}");
        }
    }
}

#[test]
fn qualified_literals_exclude_dynamic_reserved_and_forward_forms() {
    let at_limit = sheet("1.0", &format!("p:id='{}'", "é".repeat(2048)));
    selected(&[(PRINCIPAL, &at_limit)]).unwrap();
    for (version, attrs) in [
        ("2.0", "p:id='plain'"),
        ("1.0", "xml:base='uri'"),
        ("1.0", "xml:lang='{@lang}'"),
        ("1.0", "p:id='{.}'"),
        ("1.0", "p:id='{{}}'"),
        ("1.0", "xsl:unknown='literal'"),
        ("1.0", &format!("p:id='{}x'", "é".repeat(2048))),
    ] {
        let style = sheet(version, attrs);
        let err = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(err.code, "FXAR0031", "{attrs}");
        assert_eq!(err.category, FailureCategory::Unsupported);
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn context_names_and_namespace_count_charge_retained_bytes() {
    let xml = r#"<doc xmlns:p="urn:p" xmlns:a="a" xmlns:b="b" xmlns:c="c" xmlns:d="d" xmlns:e="e" xmlns:f="f" xmlns:g="g" xmlns:h="h"><p:語/></doc>"#;
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            xml.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (profile, avt, expected) in [
        (true, "{name(.)}", "p:語"),
        (true, "{name()}", "p:語"),
        (false, "{name()}", "p:語"),
        (false, "{local-name()}", "語"),
        (true, "{count(namespace::*)}", "10"),
    ] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="/"><xsl:for-each select="doc/*"><v a="{avt}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let program = compiler_program(&style, profile);
        let run = |control: &mut InvocationControl| {
            execute_program(&program, &source, "context-name", control)
        };
        let limited = |result_text_bytes| {
            InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    result_text_bytes,
                    ..WorkLimits::unbounded()
                },
            )
        };
        let error = run(&mut limited(expected.len() - 1)).unwrap_err();
        assert_eq!(error.code, "FXCT0002");
        let domain = WorkDomain::ResultTextByte;
        assert_eq!(error.work_domain, Some(domain));
        let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
        assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
        let mut exact = limited(expected.len());
        run(&mut exact).unwrap();
        assert_eq!(exact.consumed(domain), expected.len());
        assert_eq!(
            execute_compiled_stylesheet_for_test(&program, &source, "context-name").unwrap(),
            format!(r#"<v a="{expected}"></v>"#)
        );
    }
}
