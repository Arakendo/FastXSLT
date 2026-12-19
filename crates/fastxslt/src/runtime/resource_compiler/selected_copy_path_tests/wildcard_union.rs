use super::*;

fn style(select: &str, caller: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
      <xsl:output method="xml" omit-xml-declaration="yes"/>
      <xsl:template match="/">{caller}</xsl:template>
      <xsl:template match="r"><xsl:copy-of select="{select}"/></xsl:template>
    </xsl:stylesheet>"#
    )
}

fn input(xml: &str) -> Document {
    Document::from_parsed(
        parse_document(
            "urn:union",
            xml.as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn wildcard_union_orders_attributes_before_elements_and_recovers_by_caller() {
    let source = input("<r k='é'>skip<a>A</a><!--skip--><b/></r>");
    for select in ["*|@*", "@* | *"] {
        for (caller, expected) in [
            (
                "<out><xsl:apply-templates/></out>",
                r#"<out k="é"><a>A</a><b></b></out>"#,
            ),
            ("<xsl:apply-templates/>", "<a>A</a><b></b>"),
            (
                "<out>first<xsl:apply-templates/></out>",
                "<out>first<a>A</a><b></b></out>",
            ),
        ] {
            let compiled = selected(&[(PRINCIPAL, &style(select, caller))]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "copy", &mut measured).unwrap(),
                expected
            );
            let nodes = measured.consumed(WorkDomain::ResultNode);
            let bytes = measured.consumed(WorkDomain::ResultTextByte);
            assert!(bytes >= 3);
            for (n, b) in [(nodes - 1, bytes), (nodes, bytes - 1), (nodes, bytes)] {
                let mut bounded = InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        result_nodes: n,
                        result_text_bytes: b,
                        ..WorkLimits::unbounded()
                    },
                );
                let actual = execute(&compiled, &source, "bounded", &mut bounded);
                if n == nodes && b == bytes {
                    assert_eq!(actual.unwrap(), expected);
                } else {
                    assert!(actual.unwrap_err().contains("FXCT0002"));
                }
            }
            let mut cancel =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 1);
            assert!(
                execute(&compiled, &source, "cancel", &mut cancel)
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
    }
}

#[test]
fn wildcard_union_keeps_namespace_fixup_and_excludes_adjacent_shapes() {
    let xml = style("*|@*", "<out><xsl:apply-templates/></out>");
    let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
    let source = input("<r xmlns:p='urn:p' p:k='雪'/>");
    assert_eq!(
        execute(
            &compiled,
            &source,
            "namespace",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        r#"<out xmlns:ns0="urn:p" ns0:k="雪"></out>"#
    );
    for changed in [
        xml.replace("1.0", "2.0"),
        xml.replace("*|@*", "*|@id"),
        xml.replace("*|@*", "*|@*|text()"),
        xml.replace("<xsl:copy-of", "before<xsl:copy-of"),
        xml.replace(r#"match="r""#, r#"match="r" name="also""#),
    ] {
        let failure = selected(&[(PRINCIPAL, &changed)]).unwrap_err();
        assert_eq!(failure.code, "FXAR0031");
        assert_eq!(failure.location.unwrap().resource, PRINCIPAL);
    }
    assert_eq!(program("1.0", "*|@*", false).unwrap_err().code, "FXAR0031");
}

#[test]
fn overlapping_children_copy_once_in_document_order_across_parents() {
    let source = input(
        "<r><g><b>B</b>text<a>A</a><!--skip--><b>C</b></g><h><a>skip</a></h><g><c>D</c></g></r>",
    );
    let caller = "<out><xsl:apply-templates/></out>";
    for select in ["g/* | g/a | g/b", "g/b|g/a|g/*", "g/b|g/*|g/b", "g/*|g/c"] {
        let sheet = style(select, caller);
        for profile in [false, true] {
            let compiled = compiler_program(&sheet, profile);
            let run =
                |control: &mut InvocationControl| execute(&compiled, &source, "overlap", control);
            let mut measured = InvocationControl::unbounded();
            let expected = "<out><b>B</b><a>A</a><b>C</b><c>D</c></out>";
            assert_eq!(run(&mut measured).unwrap(), expected);
            let nodes = measured.consumed(WorkDomain::ResultNode);
            for limit in [nodes - 1, nodes] {
                let mut limits = WorkLimits::unbounded();
                limits.result_nodes = limit;
                let value = run(&mut InvocationControl::new(
                    CancellationToken::new(),
                    limits,
                ));
                if limit == nodes {
                    assert_eq!(value.unwrap(), expected);
                } else {
                    assert!(value.unwrap_err().contains("FXCT0002"));
                }
            }
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathNodeVisit, 1);
            assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
            assert_eq!(run(&mut InvocationControl::unbounded()).unwrap(), expected);
        }
    }
    for path in [
        "g/*|h/a",
        "g/*|g/@a",
        "g/*|g/a[1]",
        "g/*|g/a|g/b|g/c",
        "g/*|g/*",
        "g/a|g/b",
        "g/*|g//a",
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &style(path, caller))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
    let forward = style("g/*|g/a", caller).replace("1.0", "2.0");
    assert_eq!(
        selected(&[(PRINCIPAL, &forward)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn positioned_sibling_union_filters_before_document_order_and_deduplication() {
    let source = input(
        "<r><wrap><g><b>N</b></g></wrap><g><a>A</a><b>B</b></g><s><c>C</c></s>text<!--skip--><t><d>D</d></t><z/></r>",
    );
    let caller = "<out><xsl:apply-templates/></out>";
    for (position, tail) in [(1, "<d>D</d>"), (2, "<c>C</c>"), (3, ""), (99, "")] {
        let reverse = format!("z/preceding-sibling::*[{position}]/*");
        let expected = format!("<out><b>N</b><a>A</a><b>B</b>{tail}</out>");
        for select in [
            format!("//g/b | {reverse} | g/a | g/*"),
            format!("g/*|g/a|{reverse}|//g/b"),
        ] {
            let sheet = style(&select, caller);
            for profile in [true, false] {
                let compiled = compiler_program(&sheet, profile);
                let run = |control: &mut InvocationControl| {
                    execute(&compiled, &source, "reverse", control)
                };
                let mut measured = InvocationControl::unbounded();
                assert_eq!(run(&mut measured).unwrap(), expected);
                let visits = measured.consumed(WorkDomain::XPathNodeVisit);
                let limited = |xpath_node_visits| {
                    InvocationControl::new(
                        CancellationToken::new(),
                        WorkLimits {
                            xpath_node_visits,
                            ..WorkLimits::unbounded()
                        },
                    )
                };
                assert!(
                    run(&mut limited(visits - 1))
                        .unwrap_err()
                        .contains("FXCT0002")
                );
                let mut cancelled = InvocationControl::unbounded()
                    .cancelling_on_charge(WorkDomain::XPathNodeVisit, visits / 2);
                assert!(run(&mut cancelled).unwrap_err().contains("FXCT0001"));
                assert_eq!(run(&mut limited(visits)).unwrap(), expected);
            }
        }
    }
}

#[test]
fn positioned_sibling_union_rejects_adjacent_forms() {
    let caller = "<out><xsl:apply-templates/></out>";
    let path = "//g/b|z/preceding-sibling::*[2]/*|g/a|g/*";
    for select in [
        path.replace("[2]", "[0]"),
        path.replace("[2]", "[last()]"),
        path.replace("[2]", "[4294967296]"),
        path.replace("preceding-", "following-"),
        path.replace("g/a", "h/a"),
        path.replace("g/a", "g/*"),
        path.replace("g/a", "g/@a"),
        path.replace("//g/b", "g/b"),
        path.replace("z/", "document('other.xml')/z/"),
        format!("{path}|g/c"),
        format!("{path}{}", " ".repeat(4096)),
    ] {
        let error = selected(&[(PRINCIPAL, &style(&select, caller))]).unwrap_err();
        assert_eq!(error.code, "FXAR0031", "{select}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
    let forward = style(path, caller).replace("1.0", "2.0");
    assert_eq!(
        selected(&[(PRINCIPAL, &forward)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}
