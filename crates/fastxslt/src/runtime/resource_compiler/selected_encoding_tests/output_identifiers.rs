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
        check_output(declaration, body, expected, accepted_writes);
    }
}

fn check_output(declaration: &str, body: &str, expected: &str, accepted_writes: usize) {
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
        sheet("method='html' doctype-public='A' doctype-system=' '"),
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
fn html_options_require_effective_html_utf8() {
    for (decl, expected) in [
        (
            "<xsl:output method='html' version='4.01'/>",
            "<html></html>",
        ),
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
fn html_system_identifier_limits_and_exclusions() {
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
        style(&format!("{PUBLIC}{SYSTEM}<xsl:output method='xml'/>")),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn html_identifier_pairs_preserve_order_quoting_and_graph_precedence() {
    let pair = "<xsl:output method='html' doctype-system='a&quot;b' doctype-public='ABC' indent='no' encoding='UTF-8'/>";
    check_output(
        pair,
        "<html/>",
        r#"<!DOCTYPE html PUBLIC "ABC" 'a"b'><html></html>"#,
        2,
    );
    let expected = r#"<!DOCTYPE html PUBLIC "-//Example//DTD Test//EN" "urn:test"><html></html>"#;
    check_output(&format!("{PUBLIC}{SYSTEM}"), "<html/>", expected, 2);
    let combined = format!("{PUBLIC}{SYSTEM}");
    for (link, decl, principal, allowed) in [
        ("include", PUBLIC, SYSTEM, true),
        ("import", PUBLIC, SYSTEM, false),
        (
            "import",
            "<xsl:output method='html' doctype-public='OLD' doctype-system='urn:old'/>",
            combined.as_str(),
            true,
        ),
    ] {
        let parent = output_stylesheet(
            "1.0",
            &format!("<xsl:{link} href='child.xsl'/>{principal}"),
            "<html/>",
        );
        let child = format!(
            "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'>{decl}</xsl:stylesheet>"
        );
        let compiled = selected(&[
            (PRINCIPAL, &parent),
            ("https://example.invalid/child.xsl", &child),
        ]);
        if allowed {
            assert_eq!(
                execute_compiled_stylesheet_for_test(&compiled.unwrap(), &source(), "pair")
                    .unwrap(),
                expected
            );
        } else {
            // The shared import profile still requires all imported output properties to be shadowed.
            assert_eq!(compiled.unwrap_err().code, "FXST1024");
        }
    }
    for (public, system) in [(4096, 4096), (4097, 1), (1, 4097)] {
        let decl = format!(
            "<xsl:output method='html' doctype-public='{}' doctype-system='{}'/>",
            "a".repeat(public),
            "b".repeat(system)
        );
        let sheet = output_stylesheet("1.0", &decl, "<html/>");
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).is_ok(),
            public == 4096 && system == 4096
        );
    }
    let invalid = output_stylesheet("1.0", &pair.replace("ABC", "&lt;"), "<html/>");
    assert_eq!(
        selected(&[(PRINCIPAL, &invalid)]).unwrap_err().code,
        "XTSE0020"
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

#[test]
fn selected_html4_versions_use_legacy_serialization() {
    for v in ["4", "4.0", "4.01"] {
        let decl =
            format!("<xsl:output method='html' version='{v}' encoding='utf-8' indent='no'/>");
        check_output(
            &decl,
            "<html><body>é &amp; A<br/></body></html>",
            "<html><body>é &amp; A<br></body></html>",
            1,
        );
    }
    for attrs in [
        "method='html' version='5'",
        "method='html' version='1.0'",
        "method='html' version=''",
        "version='4'",
        "method='xml' version='4'",
        "method='html' encoding='UTF-16' version='4'",
        "method='html' doctype-public='ABC' version='4'",
    ] {
        let style = output_stylesheet("1.0", &format!("<xsl:output {attrs}/>"), "<html/>");
        assert_eq!(
            selected(&[(PRINCIPAL, &style)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{attrs}"
        );
    }
    let decl = "<xsl:output method='html' version='4'/>";
    for sheet in [
        output_stylesheet("2.0", decl, "<html/>"),
        output_stylesheet("1.0", &format!("{decl}{SYSTEM}"), "<html/>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

const XML_PAIR: &str =
    "<xsl:output method='xml' doctype-public='ABC' doctype-system='urn:example'/>";

#[test]
fn xml_identifier_pair_uses_the_document_element() {
    check_output(
        XML_PAIR,
        "<wml>é</wml>",
        r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE wml PUBLIC "ABC" "urn:example"><wml>é</wml>"#,
        6,
    );
    check_output(
        XML_PAIR,
        "<p:item xmlns:p='urn:p'>x</p:item>",
        r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE p:item PUBLIC "ABC" "urn:example"><p:item xmlns:p="urn:p">x</p:item>"#,
        6,
    );
    for body in ["text", "<a/><b/>"] {
        let sheet = output_stylesheet("1.0", XML_PAIR, body);
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let mut control = InvocationControl::unbounded();
        let result = execute_program(&program, &source(), "roots", &mut control).unwrap();
        let err =
            serialize_xml_bytes(&result, &program.output, "roots", 4096, &mut control).unwrap_err();
        assert_eq!(err.code, "SEPM0004");
        assert_eq!(control.consumed(WorkDomain::SerializedByte), 0);
    }
}

#[test]
fn xml_identifier_pair_rechecks_merged_settings() {
    let switched = output_stylesheet(
        "1.0",
        &format!("{XML_PAIR}<xsl:output method='html'/>"),
        "<wml/>",
    );
    assert_eq!(
        selected(&[(PRINCIPAL, &switched)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
    let child = format!(
        "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'>{XML_PAIR}</xsl:stylesheet>"
    );
    for (extra, allowed) in [
        ("encoding='UTF-8' indent='yes'", true),
        ("encoding='UTF-16'", false),
        ("omit-xml-declaration='yes'", false),
        ("method='html'", false),
        ("method='xml' standalone='yes'", false),
        ("method='xml' version='1.0'", false),
        ("method='xml' cdata-section-elements='wml'", false),
    ] {
        let parent = output_stylesheet(
            "1.0",
            &format!("<xsl:include href='child.xsl'/><xsl:output {extra}/>"),
            "<wml/>",
        );
        let compiled = selected(&[
            (PRINCIPAL, &parent),
            ("https://example.invalid/child.xsl", &child),
        ]);
        if allowed {
            assert!(compiled.is_ok(), "{extra}: {compiled:?}");
        } else {
            assert_eq!(
                compiled.unwrap_err().category,
                FailureCategory::Unsupported,
                "{extra}"
            );
        }
    }
}

#[test]
fn inferred_doctype_preserves_root_method_and_identifier_bounds() {
    let system = "<xsl:output doctype-system='urn:doc'/>";
    let pair = "<xsl:output doctype-public='ABC' doctype-system='urn:doc'/>";
    check_output(
        system,
        "<r/>",
        r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE r SYSTEM "urn:doc"><r/>"#,
        7,
    );
    check_output(
        pair,
        "<r>é</r>",
        r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE r PUBLIC "ABC" "urn:doc"><r>é</r>"#,
        7,
    );
    let xhtml = "<html xmlns='http://www.w3.org/1999/xhtml'>x</html>";
    check_output(
        pair,
        xhtml,
        r#"<?xml version="1.0" encoding="UTF-8"?><!DOCTYPE html PUBLIC "ABC" "urn:doc"><html xmlns="http://www.w3.org/1999/xhtml">x</html>"#,
        7,
    );
    let sheet = |decl: &str, body: &str| output_stylesheet("1.0", decl, body);
    let bounded = |size| sheet(&system.replace("urn:doc", &"é".repeat(size)), "<r/>");
    assert!(
        selected(&[(PRINCIPAL, &bounded(2048))])
            .unwrap()
            .output
            .method
            .is_none()
    );
    let bad = sheet(&pair.replace("ABC", "&lt;"), "<r/>");
    assert_eq!(selected(&[(PRINCIPAL, &bad)]).unwrap_err().code, "XTSE0020");
    for other in [
        bounded(2049),
        sheet(system, "<HtMl/>"),
        sheet(system, "<a/><b/>"),
        sheet(system, "<r xmlns='urn:r'/>"),
        sheet(system, "<xsl:element name='root'/>"),
        sheet("<xsl:output doctype-public='id'/>", "<r>content</r>"),
        sheet("<xsl:output doctype-system=' '/>", "<r/>"),
        sheet("<xsl:output doctype-system='id' indent='yes'/>", "<r/>"),
        sheet(&format!("{system}<xsl:output method='html'/>"), "<r/>"),
        output_stylesheet("2.0", pair, "<r/>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
    let dep = "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'/>";
    let parent = sheet(&format!("<xsl:include href='dep.xsl'/>{system}"), "<r/>");
    assert_eq!(
        selected(&[
            (PRINCIPAL, &parent),
            ("https://example.invalid/dep.xsl", dep)
        ])
        .unwrap_err()
        .category,
        FailureCategory::Unsupported
    );
}

#[test]
fn inferred_xml_keeps_public_identifier_without_emitting_a_doctype() {
    let public = "<xsl:output doctype-public='id'/>";
    check_output(
        public,
        "<r/>",
        r#"<?xml version="1.0" encoding="UTF-8"?><r></r>"#,
        1,
    );
    let sheet = |declaration: &str, body: &str| output_stylesheet("1.0", declaration, body);
    let max = "A".repeat(4096);
    let bounded = sheet(&public.replace("'id'", &format!("'{max}'")), "<r/>");
    let program = selected(&[(PRINCIPAL, &bounded)]).unwrap();
    assert_eq!(program.output.doctype_public.as_deref(), Some(max.as_str()));
    assert!(program.output.method.is_none() && program.output.doctype_system.is_none());
    let bad = sheet(&public.replace("id", "&lt;"), "<r/>");
    assert_eq!(selected(&[(PRINCIPAL, &bad)]).unwrap_err().code, "XTSE0020");
    for other in [
        bounded.replace(&max, &format!("{max}A")),
        sheet(public, "<HtMl/>"),
        sheet(public, "<html xmlns='http://www.w3.org/1999/xhtml'/>"),
        sheet(public, "<r xmlns='urn:r'/>"),
        sheet(public, "<r a='1'/>"),
        sheet(public, "<r/><s/>"),
        sheet("<xsl:output doctype-public=' '/>", "<r/>"),
        sheet("<xsl:output doctype-public='id' indent='yes'/>", "<r/>"),
        sheet("<xsl:output method='xml' doctype-public='id'/>", "<r/>"),
        output_stylesheet("2.0", public, "<r/>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
    let parent = sheet(&format!("<xsl:include href='dep.xsl'/>{public}"), "<r/>");
    let dep = "<xsl:stylesheet xmlns:xsl='http://www.w3.org/1999/XSL/Transform' version='1.0'/>";
    assert_eq!(
        selected(&[
            (PRINCIPAL, &parent),
            ("https://example.invalid/dep.xsl", dep)
        ])
        .unwrap_err()
        .category,
        FailureCategory::Unsupported
    );
}

#[test]
fn significant_text_before_html_forces_inferred_xml() {
    let public = "<xsl:output doctype-public='id'/>";
    for text in ["leading", "\u{a0}", "  雪"] {
        let body = format!("<xsl:text>{text}</xsl:text><HtMl><br/></HtMl>");
        let style = output_stylesheet("1.0", public, &body);
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        assert!(program.output.method.is_none());
        assert_eq!(program.output.doctype_public.as_deref(), Some("id"));
        check_output(
            public,
            &body,
            &format!(r#"<?xml version="1.0" encoding="UTF-8"?>{text}<HtMl><br></br></HtMl>"#),
            1,
        );
    }
    let body = "<xsl:text>first</xsl:text><html/>";
    let style = output_stylesheet("1.0", public, body);
    for other in [
        style.replace("first", " &#x9;&#xA;"),
        style.replace("first", &"x".repeat(4097)),
        style.replace("<xsl:text>", "<xsl:text disable-output-escaping='yes'>"),
        style.replace("<html/>", "<html xmlns='http://www.w3.org/1999/xhtml'/>"),
        style.replace("<html/>", "<html/><other/>"),
        style.replace("doctype-public", "doctype-system"),
        style.replace("doctype-public", "doctype-system='sys' doctype-public"),
        style.replace("match=\"/\"", "match=\"doc\""),
        output_stylesheet("2.0", public, body),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn preserved_whitespace_before_foreign_html_keeps_xml_system_doctype() {
    let system = "<xsl:output doctype-system='urn:doc'/>";
    let body =
        "<xsl:text xml:space='preserve'>  &#x9;</xsl:text><html xmlns='urn:foreign'><br/></html>";
    check_output(
        system,
        body,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>  \t<!DOCTYPE html SYSTEM \"urn:doc\"><html xmlns=\"urn:foreign\"><br/></html>",
        7,
    );
    let style = output_stylesheet("1.0", system, body);
    let program = selected(&[(PRINCIPAL, &style)]).unwrap();
    assert!(program.output.method.is_none());
    assert_eq!(program.output.doctype_system.as_deref(), Some("urn:doc"));
    for other in [
        style.replace("  &#x9;", "&#xA0;"),
        style.replace("urn:foreign", "http://www.w3.org/1999/xhtml"),
        style.replace(" xmlns='urn:foreign'", ""),
        style.replace("preserve", "default"),
        style.replace("xml:space", "disable-output-escaping='yes' xml:space"),
        style.replace("</html>", "</html><more/>"),
        style.replace("doctype-system", "doctype-public"),
        style.replace(system, ""),
        style.replace(system, "<xsl:output method='xml'/>"),
        output_stylesheet("2.0", system, body),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn empty_html_version_is_absent_for_standalone_named_root_copy() {
    let declaration = "<xsl:output method='html' version=''/>";
    let copy = "<xsl:copy-of select='/r'/>";
    check_output(declaration, copy, "<r></r>", 1);
    let style = output_stylesheet("1.0", declaration, copy);
    let program = selected(&[(PRINCIPAL, &style)]).unwrap();
    assert_eq!(program.output.method.as_deref(), Some("html"));
    assert!(program.output.version.is_none() && program.output.html_version.is_none());
    for (old, new) in [
        ("version=''", "version=' '"),
        ("version=''", "version='5'"),
        ("version=''", "version='' indent='no'"),
        ("method='html'", "method='xml'"),
        ("1.0", "2.0"),
        ("select='/r'", "select='r'"),
        ("select='/r'", "select='/r/a'"),
        ("match=\"/\"", "match=\"doc\""),
        (copy, "<html/>"),
    ] {
        let changed = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{changed}"
        );
    }
    for link in ["include", "import"] {
        let parent = output_stylesheet("1.0", &format!("<xsl:{link} href='dep.xsl'/>"), "");
        assert_eq!(
            selected(&[
                (PRINCIPAL, &parent),
                ("https://example.invalid/dep.xsl", &style)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}
