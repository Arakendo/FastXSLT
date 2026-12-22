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

#[test]
fn two_local_exclusions_use_namespace_uris_and_end_at_the_literal() {
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
        xmlns:p="urn:first" xmlns:also="urn:first" xmlns:q="urn:second" xmlns:k="urn:keep">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:template match="doc"><out id="雪" xsl:exclude-result-prefixes="p q"/><after/></xsl:template>
    </xsl:stylesheet>"#;
    let source = Document::from_parsed(
        parse_document("urn:source", b"<doc/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for prefixes in ["p q", " q  p ", "also p"] {
        let xml = style.replace("p q", prefixes);
        for profile in [false, true] {
            let program = compiler_program(&xml, profile);
            let run = |control: &mut InvocationControl| {
                execute_program(&program, &source, "local", control)
            };
            let limit = |result_text_bytes| {
                InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        result_text_bytes,
                        ..WorkLimits::unbounded()
                    },
                )
            };
            assert_eq!(run(&mut limit(2)).unwrap_err().code, "FXCT0002");
            let mut cancel =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 0);
            assert_eq!(run(&mut cancel).unwrap_err().code, "FXCT0001");
            run(&mut limit(3)).unwrap();
            let rendered =
                execute_compiled_stylesheet_for_test(&program, &source, "render").unwrap();
            let (out, after) = rendered.split_once("<after").unwrap();
            assert!(out.contains("urn:keep") && out.contains("雪"), "{out}");
            assert!(!out.contains("urn:first"), "{out}");
            assert_eq!(out.contains("urn:second"), prefixes == "also p");
            for uri in ["urn:first", "urn:second", "urn:keep"] {
                assert!(after.contains(uri), "{after}");
            }
        }
    }
    for (old, new) in [
        ("p q", "p unknown"),
        ("p q", "p p"),
        ("p q", "xml p"),
        ("p q", "p q k"),
        ("p q", "#default q"),
        ("<out ", "<k:out "),
        ("id=", "k:id="),
        ("雪", "{@v}"),
        ("/><after", "><inner/></out><after"),
    ] {
        let xml = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{xml}"
        );
    }
}

#[test]
fn matched_name_uses_unqualified_element_focus_and_ignores_stylesheet_pi() {
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="xml" omit-xml-declaration="yes"/>
      <xsl:template match="/"><xsl:apply-templates select="//item[photo]/*"/></xsl:template>
      <xsl:template match="entry"><xsl:element name="{name()}"><outer><?pi ignored?><inner/></outer></xsl:element></xsl:template>
    </xsl:stylesheet>"#;
    let source = Document::from_parsed(parse_document("urn:source", b"<r xmlns:p='urn:decoy'><item><photo/><entry/><p:entry/></item><item><entry/></item></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
    let expected = "<entry><outer><inner></inner></outer></entry>";
    for profile in [true, false] {
        let program = compiler_program(style, profile);
        let run = |control: &mut InvocationControl| execute(&program, &source, "matched", control);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(run(&mut measured).unwrap(), expected);
        for domain in [
            WorkDomain::ResultNode,
            WorkDomain::XPathNodeVisit,
            WorkDomain::SerializedByte,
        ] {
            let limited = |count| {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::ResultNode => limits.result_nodes = count,
                    WorkDomain::XPathNodeVisit => limits.xpath_node_visits = count,
                    WorkDomain::SerializedByte => limits.serialized_bytes = count,
                    _ => unreachable!(),
                }
                InvocationControl::new(CancellationToken::new(), limits)
            };
            let count = measured.consumed(domain);
            assert!(count > 0);
            assert!(
                run(&mut limited(count - 1))
                    .unwrap_err()
                    .contains("FXCT0002")
            );
            let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
            assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
            assert_eq!(run(&mut limited(count)).unwrap(), expected);
        }
    }
    for xml in [
        style.replace("entry", "*"),
        style
            .replace("entry", "p:entry")
            .replace("version=", "xmlns:p='urn:p' version="),
        style.replace("match=\"entry\"", "match='entry' name='callable'"),
        style.replace("{name()}", "{name(.)}"),
        style.replace("element name=", "element namespace='urn:test' name="),
        style
            .replace("element name=", "element xmlns='urn:test' name=")
            .replace("<outer>", "<outer xmlns=''>"),
        style.replace("<inner/>", "<inner id='a'/>"),
        style.replace("<inner/>", "<xsl:text>other</xsl:text>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{xml}"
        );
    }
}

#[test]
fn excluded_bindings_return_only_where_qualified_children_need_them() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"
        xmlns:p="urn:one" xmlns:q="urn:two" xmlns:k="urn:keep">
        <xsl:template match="doc"><out title="雪" xsl:exclude-result-prefixes="p q">
            <p:first/><q:second><q:leaf/></q:second>
        </out><after/></xsl:template></xsl:stylesheet>"#;
    let source = Document::from_parsed(
        parse_document("urn:source", b"<doc/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for prefixes in ["p q", "p"] {
        let style = sheet.replace("p q", prefixes);
        for profile in [true, false] {
            let program = compiler_program(&style, profile);
            let run = |control: &mut InvocationControl| {
                execute_program(&program, &source, "children", control)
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
            assert_eq!(run(&mut limited(2)).unwrap_err().code, "FXCT0002");
            assert_eq!(
                run(&mut InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::ResultNode, 1))
                .unwrap_err()
                .code,
                "FXCT0001"
            );
            run(&mut limited(3)).unwrap();
            let xml = execute_compiled_stylesheet_for_test(&program, &source, "children").unwrap();
            let (out, after) = xml.split_once("</out>").unwrap();
            let (root, first) = out.split_once("<p:first").unwrap();
            let (first, second) = first.split_once("<q:second").unwrap();
            assert!(
                root.contains("urn:keep") && !root.contains("urn:one"),
                "{xml}"
            );
            assert!(first.contains("xmlns:p=\"urn:one\""), "{xml}");
            assert_eq!(root.contains("urn:two"), prefixes == "p", "{xml}");
            assert_eq!(
                second.contains("xmlns:q=\"urn:two\""),
                prefixes == "p q",
                "{xml}"
            );
            assert!(second.contains("<q:leaf>"), "{xml}");
            assert!(
                after.contains("urn:one") && after.contains("urn:two"),
                "{xml}"
            );
        }
    }
    for (old, new) in [
        ("p q", "p missing"),
        ("p q", "p q k"),
        ("p q", "#default q"),
        ("雪", "{@id}"),
        ("<p:first/>", "<first/>"),
        ("<p:first/>", "<xsl:comment/>"),
        ("<p:first/>", "<p:first id='1'/>"),
        ("<q:leaf/>", "<p:leaf/>"),
        ("<q:leaf/>", "<q:leaf><q:deep/></q:leaf>"),
        ("<p:first/>", "<p:a/><p:b/><p:c/><p:d/>"),
    ] {
        let changed = sheet.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}

// These fixtures each retain exactly one three-byte attribute value.
fn controlled_namespace_exclusion(sheet: &str, profile: bool) -> String {
    let source = Document::from_parsed(
        parse_document("urn:source", b"<doc/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let program = compiler_program(sheet, profile);
    let run =
        |control: &mut InvocationControl| execute_program(&program, &source, "default", control);
    let limited = |result_text_bytes| {
        InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                result_text_bytes,
                ..WorkLimits::unbounded()
            },
        )
    };
    assert_eq!(run(&mut limited(2)).unwrap_err().code, "FXCT0002");
    assert_eq!(
            run(&mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::ResultTextByte, 0))
            .unwrap_err()
            .code,
            "FXCT0001"
        );
    run(&mut limited(3)).unwrap();
    execute_compiled_stylesheet_for_test(&program, &source, "default").unwrap()
}

#[test]
fn default_exclusion_removes_aliases_only_in_literal_scope() {
    let sheet = r##"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
        xmlns="urn:unused" xmlns:alias="urn:unused" xmlns:p="urn:used">
        <xsl:template match="doc"><p:out p:title="雪" xsl:exclude-result-prefixes="#default"/><after/></xsl:template>
    </xsl:stylesheet>"##;
    for profile in [true, false] {
        let xml = controlled_namespace_exclusion(sheet, profile);
        let (out, after) = xml.split_once("</p:out>").unwrap();
        assert!(!out.contains("urn:unused"), "{out}");
        assert!(
            out.contains("xmlns:p=\"urn:used\"") && out.contains("p:title=\"雪\""),
            "{out}"
        );
        assert!(
            after.contains("xmlns=\"urn:unused\"") && after.contains("xmlns:alias=\"urn:unused\""),
            "{after}"
        );
    }
    for (old, new) in [
        ("xmlns=\"urn:unused\"", ""),
        ("urn:unused", "urn:used"),
        ("#default", "#default p"),
        ("p:title", "title"),
        ("p:title", "alias:title"),
        ("雪", "{@v}"),
        ("/><after", "><p:inner/></p:out><after"),
    ] {
        let changed = sheet.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}

#[test]
fn excluded_default_is_required_by_the_unprefixed_literal() {
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
        xmlns="urn:needed" xmlns:alias="urn:needed" xmlns:p="urn:p" xmlns:q="urn:q" xmlns:k="urn:keep">
        <xsl:template match="doc"><out title="雪" xsl:exclude-result-prefixes="p q #default"/><after/></xsl:template>
    </xsl:stylesheet>"#;
    for profile in [true, false] {
        let xml = controlled_namespace_exclusion(style, profile);
        let (out, after) = xml.split_once("</out>").unwrap();
        assert!(
            out.contains("xmlns=\"urn:needed\"")
                && out.contains("urn:keep")
                && out.contains("title=\"雪\""),
            "{out}"
        );
        for excluded in ["xmlns:alias=", "urn:p", "urn:q"] {
            assert!(!out.contains(excluded) && after.contains(excluded), "{xml}");
        }
    }
    for (old, new) in [
        ("p q #default", "p #default"),
        ("p q #default", "p p #default"),
        ("p q #default", "xml q #default"),
        ("p q #default", "p unknown #default"),
        ("title=", "p:title="),
        ("雪", "{@v}"),
        ("<out ", "<p:out "),
        ("/><after", "><child/></out><after"),
    ] {
        let changed = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}

#[test]
fn root_default_exclusion_is_standalone_and_keeps_required_names() {
    let style = |list: &str, literal: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
        xmlns="urn:default" xmlns:alias="urn:default" xmlns:p="urn:p" xmlns:q="urn:q" xmlns:k="urn:keep" exclude-result-prefixes="{list}">
        <xsl:template match="doc">{literal}</xsl:template></xsl:stylesheet>"#
        )
    };
    let required = style("p q #default", "<out title='雪'/>");
    let unused = style("#default", "<p:out p:title='雪'/>");
    for profile in [true, false] {
        let xml = controlled_namespace_exclusion(&required, profile);
        assert!(
            xml.contains("xmlns=\"urn:default\"")
                && xml.contains("title=\"雪\"")
                && xml.contains("urn:keep"),
            "{xml}"
        );
        assert!(
            !xml.contains("xmlns:alias=") && !xml.contains("urn:p") && !xml.contains("urn:q"),
            "{xml}"
        );
        let xml = controlled_namespace_exclusion(&unused, profile);
        assert!(
            !xml.contains("urn:default")
                && xml.contains("p:title=\"雪\"")
                && xml.contains("xmlns:p=\"urn:p\""),
            "{xml}"
        );
    }
    for changed in [
        unused.replace("xmlns=\"urn:default\"", ""),
        unused.replace("1.0", "2.0"),
        unused.replace("match=\"doc\"", "match=\"*\""),
        unused.replace("<p:out ", "<p:out xmlns='urn:changed' "),
        unused.replace("雪", "{@v}"),
        required.replace("<out ", "<out xmlns:p='urn:other' "),
        required.replace("p q #default", "p missing #default"),
        required.replace("<out title='雪'/>", "<xsl:text>雪</xsl:text>"),
        required.replace("<xsl:template", "<xsl:output method='xml'/><xsl:template"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{changed}"
        );
    }
    for link in ["include", "import"] {
        let parent = format!(
            "<xsl:stylesheet version='1.0' xmlns:xsl='http://www.w3.org/1999/XSL/Transform'><xsl:{link} href='dep.xsl'/></xsl:stylesheet>"
        );
        for dep in [&required, &unused] {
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
    }
}

fn check_excluded_constructor(style: &str, expected: &str, nodes: usize) {
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document("urn:source", b"<doc/>", super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    for profile in [true, false] {
        let program = compiler_program(style, profile);
        let run =
            |control: &mut InvocationControl| execute(&program, &source, "namespace", control);
        for (domain, total) in [
            (WorkDomain::ResultNode, nodes),
            (WorkDomain::SerializedByte, expected.len()),
        ] {
            let limited = |limit| {
                let mut limits = WorkLimits::unbounded();
                if domain == WorkDomain::ResultNode {
                    limits.result_nodes = limit;
                } else {
                    limits.serialized_bytes = limit;
                }
                InvocationControl::new(CancellationToken::new(), limits)
            };
            assert!(
                run(&mut limited(total - 1))
                    .unwrap_err()
                    .contains("FXCT0002")
            );
            assert!(
                run(&mut InvocationControl::unbounded().cancelling_on_charge(domain, 1))
                    .unwrap_err()
                    .contains("FXCT0001")
            );
            assert_eq!(run(&mut limited(total)).unwrap(), expected);
        }
    }
}

#[test]
fn excluded_prefixes_are_bound_where_computed_names_need_them() {
    let style = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0" xmlns:p="urn:one">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><wrapper xmlns:q="urn:two" xsl:exclude-result-prefixes="p q">
        <xsl:element name="q:outer"><xsl:element name="p:inner"/></xsl:element>
        </wrapper></xsl:template></xsl:stylesheet>"#;
    for order in ["p q", "q p"] {
        check_excluded_constructor(
            &style.replace("p q", order),
            r#"<wrapper><q:outer xmlns:q="urn:two"><p:inner xmlns:p="urn:one"></p:inner></q:outer></wrapper>"#,
            3,
        );
    }
    for (old, new) in [
        ("p q", "p p"),
        ("p q", "p missing"),
        ("p q", "p #default"),
        ("p:inner", "q:inner"),
        ("p:inner", "{name()}"),
        ("name=\"p:inner\"", "xmlns:p='urn:other' name='p:inner'"),
        ("name=\"q:outer\"", "namespace='urn:two' name='q:outer'"),
        ("</wrapper>", "<more/></wrapper>"),
        ("match=\"/\"", "match='doc'"),
    ] {
        let changed = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{changed}"
        );
    }
}

#[test]
fn excluded_parent_binding_does_not_suppress_a_distinct_attribute_uri() {
    let attr = r#"<xsl:attribute name="label" namespace="urn:keep">雪</xsl:attribute>"#;
    let style = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><outer xmlns:p="urn:omit" xsl:exclude-result-prefixes="p">
            <inner>{attr}</inner>
        </outer></xsl:template></xsl:stylesheet>"#
    );
    check_excluded_constructor(
        &style,
        r#"<outer><inner xmlns:ns0="urn:keep" ns0:label="雪"></inner></outer>"#,
        3,
    );
    for changed in [
        style.replace("urn:keep", "urn:omit"),
        style.replace("urn:keep", "{@uri}"),
        style.replace("<inner>", "<inner xmlns:p='urn:shadow'>"),
        style.replace("label", "p:label"),
        style.replace(attr, &attr.repeat(2)),
        style.replace(attr, &format!("<late/>{attr}")),
        style.replace("match=\"/\"", "match='doc'"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{changed}"
        );
    }
}

#[test]
fn local_extension_declaration_only_excludes_the_bound_uri() {
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:e="urn:omit" xmlns:a="urn:omit" xmlns:k="urn:keep">
        <xsl:template match="doc"><out title="雪" xsl:extension-element-prefixes="e"/></xsl:template></xsl:stylesheet>"#;
    for profile in [true, false] {
        let xml = controlled_namespace_exclusion(style, profile);
        assert!(
            !xml.contains("urn:omit")
                && xml.contains("xmlns:k=\"urn:keep\"")
                && xml.contains("title=\"雪\""),
            "{xml}"
        );
    }
    for (old, new) in [
        ("prefixes=\"e\"", "prefixes='e k'"),
        ("prefixes=\"e\"", "prefixes='missing'"),
        ("prefixes=\"e\"", "prefixes='xml'"),
        ("prefixes=\"e\"", "prefixes='xsl'"),
        ("雪", "{@v}"),
        ("<out ", "<e:out "),
        ("match=\"doc\"", "match='/'"),
        ("/></xsl:template>", "><e:run/></out></xsl:template>"),
    ] {
        let changed = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{changed}"
        );
    }
}

#[test]
fn standalone_extension_declaration_never_admits_extension_execution() {
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:e="urn:omit" xmlns:a="urn:omit" xmlns:k="urn:keep" extension-element-prefixes="e">
        <xsl:template match="doc"><out title="雪"/></xsl:template></xsl:stylesheet>"#;
    for profile in [true, false] {
        let xml = controlled_namespace_exclusion(style, profile);
        assert!(
            !xml.contains("urn:omit")
                && xml.contains("xmlns:k=\"urn:keep\"")
                && xml.contains("title=\"雪\""),
            "{xml}"
        );
    }
    for (old, new) in [
        ("prefixes=\"e\"", "prefixes='e k'"),
        ("prefixes=\"e\"", "prefixes='missing'"),
        ("1.0", "2.0"),
        ("雪", "{@title}"),
        ("match=\"doc\"", "match='/'"),
        ("<out ", "<out xmlns:e='urn:shadow' "),
        ("<out ", "<a:out "),
        ("<xsl:template", "<xsl:output method='xml'/><xsl:template"),
        (
            "/></xsl:template>",
            "><a:run><xsl:fallback/></a:run></out></xsl:template>",
        ),
    ] {
        let changed = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{changed}"
        );
    }
    for link in ["include", "import"] {
        let parent = format!(
            "<xsl:stylesheet version='1.0' xmlns:xsl='http://www.w3.org/1999/XSL/Transform'><xsl:{link} href='dep.xsl'/></xsl:stylesheet>"
        );
        assert_eq!(
            selected(&[
                (PRINCIPAL, &parent),
                ("https://example.invalid/dep.xsl", style)
            ])
            .unwrap_err()
            .category,
            FailureCategory::Unsupported
        );
    }
}
