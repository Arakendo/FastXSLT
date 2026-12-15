use super::*;

const PUBLIC: &str = "<xsl:output method='html' doctype-public='-//Example//DTD Test//EN'/>";

const SYSTEM: &str = "<xsl:output method='html' doctype-system='urn:test'/>";
#[test]
fn html_identifier_is_emitted_once_before_the_first_element() {
    for (declaration, body, expected, accepted_writes) in [
        (
            SYSTEM,
            "<html/>",
            r#"<!DOCTYPE html SYSTEM "urn:test"><html></html>"#,
            1,
        ),
        (
            "<xsl:output method='html' doctype-system='ab&quot;cd'/>",
            "<html/>",
            r#"<!DOCTYPE html SYSTEM 'ab"cd'><html></html>"#,
            1,
        ),
        (
            PUBLIC,
            "<xsl:comment>before</xsl:comment><html><body>é</body></html>",
            r#"<!--before--><!DOCTYPE html PUBLIC "-//Example//DTD Test//EN"><html><body>é</body></html>"#,
            1,
        ),
        (
            PUBLIC,
            "<p>one</p><p>two</p>",
            r#"<!DOCTYPE html PUBLIC "-//Example//DTD Test//EN"><p>one</p><p>two</p>"#,
            1,
        ),
        // Text alone can finish in one write.
        (PUBLIC, "plain", "plain", 0),
        (SYSTEM, "plain", "plain", 0),
    ] {
        let style = output_stylesheet("1.0", declaration, body);
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        let ordinary = compiler_program(&style, false);
        assert_eq!(
            execute_compiled_stylesheet_for_test(&ordinary, &source(), "reference").unwrap(),
            expected
        );
        let result = execute_program(
            &program,
            &source(),
            "html",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        let render = |limit, control: &mut InvocationControl| {
            serialize_xml_bytes(&result, &program.output, "public", limit, control)
        };
        for cap in [0, expected.len() - 1] {
            assert_eq!(
                render(cap, &mut InvocationControl::unbounded())
                    .unwrap_err()
                    .code,
                "FXSR0002"
            );
        }
        let mut cancelled = InvocationControl::unbounded()
            .cancelling_on_charge(WorkDomain::SerializedByte, accepted_writes);
        assert_eq!(
            render(expected.len(), &mut cancelled).unwrap_err().code,
            "FXCT0001"
        );
        assert_eq!(
            render(expected.len(), &mut InvocationControl::unbounded()).unwrap(),
            expected.as_bytes()
        );
    }
}

#[test]
fn html_public_identifier_bounds_and_diagnostics() {
    let sheet =
        |attrs: &str| output_stylesheet("1.0", &format!("<xsl:output {attrs}/>"), "<html/>");
    let bounded = |n| {
        sheet(&format!(
            "method='html' indent='no' encoding='utf-8' doctype-public='{}'",
            "p".repeat(n)
        ))
    };
    selected(&[(PRINCIPAL, &bounded(4096))]).unwrap();
    for bad in ["&quot;", "&lt;", "&gt;", "é"] {
        let style = sheet(&format!("method='html' doctype-public='X{bad}Y'"));
        let error = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(error.code, "XTSE0020");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    for excluded in [
        bounded(4097),
        sheet("method='html' doctype-public=' '"),
        sheet("doctype-public='A'"),
        sheet("method='xml' doctype-public='A'"),
        sheet("method='html' doctype-public='A' doctype-system='urn:blocked'"),
        sheet("method='html' encoding='ISO-8859-1' doctype-public='A'"),
        output_stylesheet("2.0", PUBLIC, "<html/>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn html_identifier_requires_effective_html_utf8() {
    for (decl, expected) in [
        (
            PUBLIC,
            r#"<!DOCTYPE html PUBLIC "-//Example//DTD Test//EN"><html></html>"#,
        ),
        (SYSTEM, r#"<!DOCTYPE html SYSTEM "urn:test"><html></html>"#),
    ] {
        for (link, setting, allowed) in [
            ("include", "encoding='UTF-8'", true),
            ("import", "method='xml'", false),
            ("import", "method='text'", false),
            ("import", "encoding='ISO-8859-1'", false),
            ("include", "encoding='UTF-16'", false),
        ] {
            let parent = output_stylesheet(
                "1.0",
                &format!("<xsl:{link} href='child.xsl'/><xsl:output {setting}/>"),
                "<html/>",
            );
            let child = format!(
                "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'>{decl}</xsl:stylesheet>"
            );
            let program = selected(&[
                (PRINCIPAL, &parent),
                ("https://example.invalid/child.xsl", &child),
            ]);
            if allowed {
                assert_eq!(
                    execute_compiled_stylesheet_for_test(&program.unwrap(), &source(), "merged")
                        .unwrap(),
                    expected
                );
            } else {
                assert_eq!(
                    program.unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{link} {setting}"
                );
            }
        }
    }
}

#[test]
fn html_system_identifier_refuses_pairs_and_limits() {
    let style = |decl: &str| output_stylesheet("1.0", decl, "<html/>");
    let bounded = |n| {
        style(&format!(
            "<xsl:output method='html' doctype-system='{}'/>",
            "a".repeat(n)
        ))
    };
    selected(&[(PRINCIPAL, &bounded(4096))]).unwrap();
    for excluded in [
        bounded(4097),
        style("<xsl:output method='html' doctype-system=' '/>"),
        style("<xsl:output method='xml' doctype-system='a'/>"),
        style("<xsl:output doctype-system='a'/>"),
        output_stylesheet("2.0", SYSTEM, "<html/>"),
        style(&format!("{PUBLIC}{SYSTEM}")),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    let parent = style(&format!("<xsl:import href='child.xsl'/>{SYSTEM}"));
    let child = output_stylesheet("1.0", PUBLIC, "<html/>");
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

#[test]
fn html_system_identifier_with_both_quotes_fails_only_at_emission() {
    let sheet = output_stylesheet(
        "1.0",
        "<xsl:output method='html' doctype-system='a&quot;&apos;'/>",
        "<html/>",
    );
    let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
    for _ in 0..2 {
        let mut control = InvocationControl::unbounded();
        let result = execute_program(&program, &source(), "quotes", &mut control).unwrap();
        let err = serialize_xml_bytes(&result, &program.output, "quotes", 4096, &mut control)
            .unwrap_err();
        assert_eq!(err.code, "FXSR1008");
        assert_eq!(err.category, FailureCategory::Unsupported);
    }
}
