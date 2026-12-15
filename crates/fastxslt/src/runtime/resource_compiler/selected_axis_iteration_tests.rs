//! Selected source-axis iteration, focus and controls.
use super::*;

#[test]
fn selected_b18_sibling_iteration() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:sibling-iteration",
            b"<r><a/><b/><!--c--><m/>text<b/><c/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("preceding-sibling::*", "1/2:a;2/2:b;"),
            ("following-sibling::*", "1/2:b;2/2:c;"),
            ("preceding-sibling::b", "1/1:b;"),
            ("following-sibling::b", "1/1:b;"),
            ("preceding-sibling::missing", ""),
            ("following-sibling::missing", ""),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:for-each></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "iteration", &mut measured).unwrap(),
                expected
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
                    &mut InvocationControl::new(CancellationToken::new(), limits),
                );
                if limit == used {
                    assert_eq!(result.unwrap(), expected);
                } else {
                    assert!(result.unwrap_err().contains("FXCT0002"));
                }
            }
            let token = CancellationToken::new();
            token.cancel();
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::new(token, WorkLimits::unbounded())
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
            if selection == "preceding-sibling::*" {
                for excluded in [
                    "preceding-sibling::*[1]",
                    "following-sibling::*[1]",
                    "preceding-sibling::node()",
                    "preceding-sibling::p:r",
                    "preceding-sibling::r/e",
                    "ancestor::*[1]",
                ] {
                    let error =
                        selected(&[(PRINCIPAL, &xml.replace("preceding-sibling::*", excluded))])
                            .unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

#[test]
fn selected_b19_document_kind_iteration() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let source = Document::from_parsed(
        parse_document(
            "urn:document-kind-iteration",
            b"<!--before--><?a one?><r><a><!--nested--><?b two?></a><m/></r><!--after--><?c three?>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (selection, expected) in [
            ("//comment()", "1/3:before;2/3:nested;3/3:after;"),
            ("//processing-instruction()", "1/3:one;2/3:two;3/3:three;"),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;</xsl:for-each></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "iteration", &mut measured).unwrap(),
                expected
            );
            let empty = empty_kind_source();
            assert_eq!(
                execute(
                    &compiled,
                    &empty,
                    "empty",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                ""
            );
            let copy_xml = xml.replace("method=\"text\"", "method=\"xml\" omit-xml-declaration=\"yes\"")
                .replace("<xsl:value-of select=\"position()\"/>/<xsl:value-of select=\"last()\"/>:<xsl:value-of select=\".\"/>;", "<xsl:copy use-attribute-sets=\"p:still-guarded\"/>");
            let error = selected(&[(PRINCIPAL, &copy_xml)]).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "limit",
                    &mut InvocationControl::new(CancellationToken::new(), limits),
                );
                if limit == used {
                    assert_eq!(result.unwrap(), expected);
                } else {
                    assert!(result.unwrap_err().contains("FXCT0002"));
                }
            }
            let token = CancellationToken::new();
            token.cancel();
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::new(token, WorkLimits::unbounded())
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
            if selection == "//comment()" {
                for excluded in [
                    "//comment()[1]",
                    "//processing-instruction('b')[1]",
                    ".//comment()",
                    "//text()",
                    "//node()",
                    "//comment()/..",
                ] {
                    let error = selected(&[(PRINCIPAL, &xml.replace("//comment()", excluded))])
                        .unwrap_err();
                    assert_eq!(error.category, FailureCategory::Unsupported);
                    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
                }
            }
        }
    }
}

fn empty_kind_source() -> Document {
    Document::from_parsed(
        parse_document(
            "urn:empty-kinds",
            b"<r><m/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
fn b19_attribute_focus_preflight() {
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let xml = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="//c/@x"><xsl:apply-templates select="following::*"/></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="name()"/>;</xsl:template></xsl:stylesheet>"#;
    let style = Document::from_parsed(
        parse_document(
            "urn:b19:attribute-style",
            xml.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let compiled =
        crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap();
    let source = Document::from_parsed(
        parse_document(
            "urn:b19:attribute-source",
            b"<r><c x='X'><inside/></c><after/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        execute(
            &compiled,
            &source,
            "attribute-focus",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "inside;after;"
    );
}

#[test]
fn selected_b19_descendant_attribute_iteration() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b19:attribute-source",
            b"<r xmlns:p='urn:p'><c p:x='skip'/><c x='X'><inside/></c><c x='Y'/><after/></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (body, expected) in [
            (
                r#"<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>=<xsl:value-of select="."/>;"#,
                "1/2:x=X;2/2:x=Y;",
            ),
            (r#"<xsl:apply-templates select="parent::*"/>"#, "c;c;"),
            (
                r#"<xsl:apply-templates select="following::*"/>"#,
                "inside;c;after;after;",
            ),
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="//c/@x">{body}</xsl:for-each></xsl:for-each></xsl:template><xsl:template match="*"><xsl:value-of select="name()"/>;</xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
            iteration_controls(&compiled, &source, expected);
            let relative = selected(&[(PRINCIPAL, &xml.replace("//c/@x", "c/@x"))]).unwrap();
            iteration_controls(&relative, &source, expected);
            let empty = selected(&[(PRINCIPAL, &xml.replace("//c/@x", "//missing/@x"))]).unwrap();
            iteration_controls(&empty, &source, "");
            for excluded in [
                "//*/@x",
                "//c/@*",
                "//p:c/@x",
                "//c/@p:x",
                "//c/@x[1]",
                "//c/d/@x",
                "c/@x[1]",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &xml.replace("//c/@x", excluded))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported
                );
            }
        }
    }
}

fn iteration_controls(compiled: &StylesheetProgram, source: &Document, expected: &str) {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    let mut measured = InvocationControl::unbounded();
    assert_eq!(
        execute(compiled, source, "measure", &mut measured).unwrap(),
        expected
    );
    let used = measured.consumed(WorkDomain::XPathNodeVisit);
    assert!(used > 0);
    for limit in [used - 1, used] {
        let mut limits = WorkLimits::unbounded();
        limits.xpath_node_visits = limit;
        let result = execute(
            compiled,
            source,
            "limit",
            &mut InvocationControl::new(CancellationToken::new(), limits),
        );
        if limit == used {
            assert_eq!(result.unwrap(), expected);
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
    }
    let token = CancellationToken::new();
    token.cancel();
    assert!(
        execute(
            compiled,
            source,
            "cancel",
            &mut InvocationControl::new(token, WorkLimits::unbounded())
        )
        .unwrap_err()
        .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            compiled,
            source,
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
}

#[test]
fn selected_b19_absolute_descendant_elements() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b19:descendant-source",
            b"<?p top?><r k='ignore'><a/><!--ignore--><m>ignore<b/></m></r>",
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:for-each select="/descendant::*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:for-each>|<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        iteration_controls(
            &selected(&[(PRINCIPAL, &xml)]).unwrap(),
            &source,
            "1/4:r;2/4:a;3/4:m;4/4:b;|m",
        );
        for excluded in [
            "descendant::*",
            "/descendant::node()",
            "/descendant::r",
            "/descendant::*[1]",
            "/descendant::*/@k",
            "/descendant::*/*",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &xml.replace("/descendant::*", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b20_root_named_descendants() {
    let source = Document::from_parsed(parse_document("urn:named-descendants", b"<r><xx><a/><xx><b/></xx><c/></xx><xx xmlns='urn:other'><wrong/></xx><m>text<!--c--><?p x?></m></r>", super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/m"><xsl:for-each select="//xx/descendant::*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name(.)"/>;</xsl:for-each>|<xsl:value-of select="name(.)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        iteration_controls(
            &selected(&[(PRINCIPAL, &xml)]).unwrap(),
            &source,
            "1/4:a;2/4:xx;3/4:b;4/4:c;|m",
        );
        iteration_controls(
            &selected(&[(
                PRINCIPAL,
                &xml.replace("//xx/descendant::*", "//absent/descendant::*"),
            )])
            .unwrap(),
            &source,
            "|m",
        );
        for excluded in [
            "xx/descendant::*",
            "//p:xx/descendant::*",
            "//xx/descendant::node()",
            "//xx/descendant::*[1]",
            "//xx/descendant::*/*",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &xml.replace("//xx/descendant::*", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b29_explicit_attribute_axis_iteration() {
    use crate::execution_control_experiment::WorkDomain;
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:for-each select="attribute::*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>=<xsl:value-of select="."/>;<xsl:for-each select=".."><xsl:value-of select="name()"/></xsl:for-each>|</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            for (xml, expected) in [
                ("<r a=''> <child/> </r>", "1/1:a=;r|!r"),
                ("<r xmlns:p='urn:p' p:a='雪'/>", "1/1:p:a=雪;r|!r"),
                ("<r xmlns='urn:r'/>", ""),
                ("<r xmlns:p='urn:p'><child a='not-selected'/></r>", "!r"),
                ("<r a='A' b='B'/>", "1/2:a=A;r|2/2:b=B;r|!r"),
            ] {
                let source = Document::from_parsed(
                    parse_document(
                        "urn:b29:attributes",
                        xml.as_bytes(),
                        super::super::super::XML_LIMITS,
                    )
                    .unwrap(),
                )
                .unwrap();
                iteration_controls(&compiled, &source, expected);
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
            }
            for selection in [
                "attribute::*[1]",
                "attribute::*/..",
                "attribute::node()",
                "namespace::*",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("attribute::*", selection))])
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
fn selected_b29_relative_descendant_attributes() {
    use crate::execution_control_experiment::WorkDomain;
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (focus, xml, expected) in [
                (
                    "current()",
                    "<r a='A'><c b='B'/><d c='C'/></r>",
                    "1/3:a=A;r|2/3:b=B;c|3/3:c=C;d|!",
                ),
                (
                    "r",
                    "<r a='A'> <c b='B'/><d c='C'/></r>",
                    "1/3:a=A;r|2/3:b=B;c|3/3:c=C;d|!r",
                ),
                (
                    "r/c",
                    "<r a='X'><c b='B'><d c='C'/></c><e z='Z'/></r>",
                    "1/2:b=B;c|2/2:c=C;d|!c",
                ),
                ("r/@a", "<r a='A'><c b='B'/></r>", "!a"),
                (
                    "current()",
                    "<r xmlns:p='urn:p' p:a='雪'><c xmlns='urn:c' b=''/></r>",
                    "1/2:p:a=雪;r|2/2:b=;c|!",
                ),
                ("r", "<r xmlns:p='urn:p'><c/></r>", "!r"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:for-each select=".//@*"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>=<xsl:value-of select="self::node()"/>;<xsl:for-each select=".."><xsl:value-of select="name()"/></xsl:for-each>|</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                let source = Document::from_parsed(
                    parse_document(
                        "urn:b29:descendant-attributes",
                        xml.as_bytes(),
                        super::super::super::XML_LIMITS,
                    )
                    .unwrap(),
                )
                .unwrap();
                iteration_controls(&compiled, &source, expected);
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
                for selection in [".//@*[1]", ".//@*/..", ".//namespace::*"] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &style.replace(".//@*", selection))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported,
                        "{selection}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b29_rooted_attribute_presence_iteration() {
    use crate::execution_control_experiment::WorkDomain;
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (xml, expected) in [
                (
                    "<r a=''><x/><c b='B' d='D'/><e xmlns='urn:e' z='Z'/></r>",
                    "1/3:r;2/3:c;3/3:e;!x",
                ),
                ("<r xmlns:p='urn:p'><x/><p:c p:a=''/></r>", "1/1:p:c;!x"),
                ("<r xmlns:p='urn:p'> <x/><c xmlns='urn:c'/></r>", "!x"),
            ] {
                let style = format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/x"><xsl:for-each select="//*[@*]"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>;</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                );
                let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                let source = Document::from_parsed(
                    parse_document(
                        "urn:b29:attribute-presence",
                        xml.as_bytes(),
                        super::super::super::XML_LIMITS,
                    )
                    .unwrap(),
                )
                .unwrap();
                iteration_controls(&compiled, &source, expected);
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
                for selection in ["//*[@*][1]", "//*[@a]", ".//*[@*]", "//*[@* and @a]"] {
                    assert_eq!(
                        selected(&[(PRINCIPAL, &style.replace("//*[@*]", selection))])
                            .unwrap_err()
                            .category,
                        FailureCategory::Unsupported,
                        "{selection}"
                    );
                }
            }
        }
    }
}

#[test]
fn selected_b29_abbreviated_attribute_iteration() {
    use crate::execution_control_experiment::WorkDomain;
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            for (focus, xml, expected) in [
                (
                    "r",
                    "<r a='A' b='B'><c d='D'/></r>",
                    "1/2:a=A;r|2/2:b=B;r|!r",
                ),
                (
                    "r",
                    "<r xmlns:p='urn:p' p:a='雪' b=''/>",
                    "1/2:p:a=雪;r|2/2:b=;r|!r",
                ),
                ("*", "<r xmlns='urn:r' a='A'/>", "1/1:a=A;r|!r"),
                ("r", "<r xmlns:p='urn:p'><c a='A'/></r>", "!r"),
                ("current()", "<r a='A'/>", "!"),
                ("r/@a", "<r a='A'/>", "!a"),
                ("r/text()", "<r a='A'>text</r>", "!"),
            ] {
                let source = Document::from_parsed(
                    parse_document(
                        "urn:b29:abbreviated-attributes",
                        xml.as_bytes(),
                        super::super::super::XML_LIMITS,
                    )
                    .unwrap(),
                )
                .unwrap();
                for selection in ["@*", "attribute::*"] {
                    let style = format!(
                        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="{focus}"><xsl:for-each select="{selection}"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="name()"/>=<xsl:value-of select="."/>;<xsl:for-each select=".."><xsl:value-of select="name()"/></xsl:for-each>|</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                    );
                    let style = if focus == "r/text()" {
                        style
                            .replace(
                                "select=\"r/text()\">",
                                "select=\"r\"><xsl:for-each select=\"text()\">",
                            )
                            .replace(
                                "</xsl:for-each></xsl:template>",
                                "</xsl:for-each></xsl:for-each></xsl:template>",
                            )
                    } else {
                        style
                    };
                    let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
                    iteration_controls(&compiled, &source, expected);
                    assert!(
                        execute(
                            &compiled,
                            &source,
                            "cancel",
                            &mut InvocationControl::unbounded()
                                .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
            }
        }
    }
}

#[test]
fn selected_b29_descendant_direct_text_iteration() {
    use crate::execution_control_experiment::WorkDomain;
    use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;
    for version in ["1.0", "2.0", "3.0"] {
        for (strip, expected) in [
            (
                "",
                "1/4:A;Author|2/4:B;Author|3/4:C;Author|4/4: ;Author|!focus",
            ),
            (
                r#"<xsl:strip-space elements="*"/>"#,
                "1/3:A;Author|2/3:B;Author|3/3:C;Author|!focus",
            ),
        ] {
            let style = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/focus"><xsl:for-each select="//Author/text()"><xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;<xsl:for-each select=".."><xsl:value-of select="name()"/></xsl:for-each>|</xsl:for-each>!<xsl:value-of select="name()"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
            );
            let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
            let source = Document::from_parsed(parse_document("urn:b29:direct-text",b"<r xmlns:p='urn:p'><focus/><Author>A<!--split-->B<?pi x?>C<n>not-direct</n><Author> </Author></Author><p:Author>N</p:Author><Author xmlns='urn:p'>N</Author><Author/></r>",super::super::super::XML_LIMITS).unwrap()).unwrap();
            iteration_controls(&compiled, &source, expected);
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
            let empty = selected(&[(
                PRINCIPAL,
                &style.replace("//Author/text()", "//Absent/text()"),
            )])
            .unwrap();
            assert_eq!(
                execute(
                    &empty,
                    &source,
                    "empty",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "!focus"
            );
            for selection in [
                "//Author/text()[2]",
                "//Author//text()",
                "//p:Author/text()",
                "//Author/node()",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &style.replace("//Author/text()", selection))])
                        .unwrap_err()
                        .category,
                    FailureCategory::Unsupported,
                    "{selection}"
                );
            }
        }
    }
}
