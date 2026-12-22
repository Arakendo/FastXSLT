use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_program;

fn sheet(version: &str, avt: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="{version}" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="xml" omit-xml-declaration="yes"/>
    <xsl:template match="/"><out><xsl:for-each select="doc/item"><v a="{avt}"/></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn child_avt_uses_first_matching_element_in_each_iteration() {
    let xml = r#"<doc><item>skip<!--ignored--><p:a xmlns:p="urn:q">西<x>β</x></p:a><a>later</a></item><item>none</item><item><a/><b>later</b></item></doc>"#;
    check_child_avt("{*}", xml);
    check_child_avt(
        "{a}",
        r#"<doc><item><p:a xmlns:p="urn:q">skip</p:a><b>skip</b><a>西<x>β</x></a><a>later</a></item><item><b>none</b></item><item><a/><a>later</a></item></doc>"#,
    );
}

fn check_child_avt(avt: &str, xml: &str) {
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            xml.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for profile in [true, false] {
        let program = compiler_program(&sheet("1.0", avt), profile);
        let run =
            |control: &mut InvocationControl| execute_program(&program, &source, "child", control);
        let limited = |result_text_bytes, xdm_string_value_nodes| {
            InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    xdm_string_value_nodes,
                    result_text_bytes,
                    ..WorkLimits::unbounded()
                },
            )
        };
        let bytes = "西β".len();
        for (mut short, domain) in [
            (limited(bytes - 1, 5), WorkDomain::ResultTextByte),
            (limited(bytes, 4), WorkDomain::XdmStringValueNode),
        ] {
            let error = run(&mut short).unwrap_err();
            assert_eq!(error.code, "FXCT0002");
            assert_eq!(error.work_domain, Some(domain));
            let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 1);
            assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
        }
        let mut exact = limited(bytes, 5);
        run(&mut exact).unwrap();
        assert_eq!(exact.consumed(WorkDomain::ResultTextByte), bytes);
        assert_eq!(exact.consumed(WorkDomain::XdmStringValueNode), 5);
        assert_eq!(
            execute_compiled_stylesheet_for_test(&program, &source, "serialized").unwrap(),
            r#"<out><v a="西β"></v><v a=""></v><v a=""></v></out>"#
        );
    }
}

#[test]
fn child_avt_keeps_adjacent_shapes_guarded() {
    for (version, avt) in [
        ("2.0", "{*}"),
        ("1.0", "{*[1]}"),
        ("1.0", "a{*}"),
        ("2.0", "{a}"),
        ("1.0", "{a/b}"),
        ("1.0", "{a[1]}"),
        ("1.0", "{p:a}"),
        ("1.0", "{child::a}"),
        ("1.0", "pre{a}"),
        ("1.0", "{a}{b}"),
        ("1.0", "{*}{*}"),
    ] {
        let style = sheet(version, avt);
        let err = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(err.code, "FXAR0031", "{avt}");
        assert_eq!(err.category, FailureCategory::Unsupported);
        assert!(style[err.location.unwrap().span].starts_with("<v "));
    }
}

#[test]
fn named_child_avt_caps_the_complete_lexical_value() {
    for size in [4096, 4097] {
        let style = sheet("1.0", &format!("{{{}}}", "a".repeat(size - 2)));
        let result = selected(&[(PRINCIPAL, &style)]);
        if size == 4096 {
            result.unwrap();
        } else {
            assert_eq!(result.unwrap_err().code, "FXAR0031");
        }
    }
}

#[test]
fn attribute_pair_and_text_avt_reads_first_nodes_in_expression_order() {
    let xml = r#"<doc><item b="西" a="α">one<!--gap-->two<x>nested</x>three</item><item xmlns:p="urn:q" p:a="skip" b="B"><x>skip</x>tail</item><item/></doc>"#;
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            xml.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let style = sheet("1.0", "{@a}{@b}{text()}");
    for profile in [true, false] {
        let program = compiler_program(&style, profile);
        let run =
            |control: &mut InvocationControl| execute_program(&program, &source, "pair", control);
        let limited = |xdm_string_value_nodes, result_text_bytes| {
            InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    xdm_string_value_nodes,
                    result_text_bytes,
                    ..WorkLimits::unbounded()
                },
            )
        };
        let bytes = "α西oneBtail".len();
        for (mut short, domain) in [
            (limited(5, bytes - 1), WorkDomain::ResultTextByte),
            (limited(4, bytes), WorkDomain::XdmStringValueNode),
        ] {
            let err = run(&mut short).unwrap_err();
            assert_eq!(err.code, "FXCT0002");
            assert_eq!(err.work_domain, Some(domain));
            let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 2);
            assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
        }
        let mut exact = limited(5, bytes);
        run(&mut exact).unwrap();
        assert_eq!(exact.consumed(WorkDomain::ResultTextByte), bytes);
        assert_eq!(exact.consumed(WorkDomain::XdmStringValueNode), 5);
        assert_eq!(
            execute_compiled_stylesheet_for_test(&program, &source, "pair").unwrap(),
            r#"<out><v a="α西one"></v><v a="Btail"></v><v a=""></v></out>"#
        );
    }
}

#[test]
fn attribute_pair_and_text_avt_does_not_open_general_composition() {
    for (version, avt) in [
        ("2.0", "{@a}{@b}{text()}"),
        ("1.0", "{@a}{text()}"),
        ("1.0", "{@a}{@b}"),
        ("1.0", "{@a}{@b}{@c}{text()}"),
        ("1.0", "{@p:a}{@b}{text()}"),
        ("1.0", "{@a}{@b}{text()[1]}"),
        ("1.0", "{@a}{text()}{@b}"),
        ("1.0", "{@a}-{@b}{text()}"),
        ("1.0", "{@a}{@b}{text()}x"),
    ] {
        let style = sheet(version, avt);
        let error = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031", "{avt}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn position_avt_tracks_each_iteration_and_charges_decimal_digits() {
    let style = sheet("1.0", "{position()}").replace(
        r#"<v a="{position()}"/>"#,
        r#"<v a="{position()}"><xsl:for-each select="n"><i p="{position()}"/></xsl:for-each></v>"#,
    );
    let xml = format!(
        "<doc><item>{}</item><item><n/></item></doc>",
        "<n/>".repeat(10)
    );
    let source = Document::from_parsed(
        parse_document("urn:focus", xml.as_bytes(), super::super::super::XML_LIMITS).unwrap(),
    )
    .unwrap();
    let expected = r#"<out><v a="1"><i p="1"></i><i p="2"></i><i p="3"></i><i p="4"></i><i p="5"></i><i p="6"></i><i p="7"></i><i p="8"></i><i p="9"></i><i p="10"></i></v><v a="2"><i p="1"></i></v></out>"#;
    for profile in [false, true] {
        let program = compiler_program(&style, profile);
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
            execute_program(&program, &source, "position", control)
        };
        let domain = WorkDomain::ResultTextByte;
        for (cap, charged) in [(11, 10), (13, 13)] {
            let mut short = limited(cap);
            let error = run(&mut short).unwrap_err();
            assert_eq!(error.code, "FXCT0002");
            assert_eq!(error.work_domain, Some(domain));
            assert_eq!(short.consumed(domain), charged);
        }
        let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 10);
        assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
        let mut exact = limited(14);
        run(&mut exact).unwrap();
        assert_eq!(exact.consumed(domain), 14);
        assert_eq!(
            execute_compiled_stylesheet_for_test(&program, &source, "position").unwrap(),
            expected
        );
    }
    for (version, value) in [
        ("2.0", "{position()}"),
        ("1.0", "{last()}"),
        ("1.0", "{position(.)}"),
        ("1.0", "{position()+1}"),
        ("1.0", "x{position()}"),
    ] {
        let style = sheet(version, value);
        let err = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(err.code, "FXAR0031", "{value}");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn escaped_brace_preserves_attribute_data_and_charges_each_piece() {
    let xml = r#"<doc xmlns:p="urn:p"><item a="β{.}"/><item p:a="wrong"/><item a=""/></doc>"#;
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            xml.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (avt, expected) in [
        (
            "{{{(@a)}",
            r#"<out><v a="{β{.}"></v><v a="{"></v><v a="{"></v></out>"#,
        ),
        (
            "{(@a)}}}",
            r#"<out><v a="β{.}}"></v><v a="}"></v><v a="}"></v></out>"#,
        ),
    ] {
        let style = sheet("1.0", avt);
        for profile in [true, false] {
            let program = compiler_program(&style, profile);
            let run = |control: &mut InvocationControl| {
                execute_program(&program, &source, "escaped", control)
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
            let bytes = "β{.}".len() + 3;
            let domain = WorkDomain::ResultTextByte;
            let error = run(&mut limited(bytes - 1)).unwrap_err();
            assert_eq!(error.code, "FXCT0002");
            assert_eq!(error.work_domain, Some(domain));
            let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 1);
            assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
            let mut exact = limited(bytes);
            run(&mut exact).unwrap();
            assert_eq!(exact.consumed(domain), bytes);
            assert_eq!(exact.consumed(WorkDomain::XdmStringValueNode), 2);
            assert_eq!(
                execute_compiled_stylesheet_for_test(&program, &source, "escaped").unwrap(),
                expected
            );
        }
    }
}

#[test]
fn escaped_attribute_exclusions_remain_explicit() {
    for (version, avt) in [
        ("2.0", "{{{(@a)}"),
        ("1.0", "{{{(@p:a)}"),
        ("1.0", "{{{(@a)}}}"),
        ("1.0", "{{{(@a)}{(@b)}"),
        ("1.0", "x{(@a)}}}"),
        ("1.0", "{{{(a)}"),
    ] {
        let style = sheet(version, avt);
        let error = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031", "{avt}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn attribute_and_child_union_avt_takes_first_in_document_order() {
    let xml = r#"<doc><item a="A">β<x>skip</x></item><item><!--skip--><x>西<y>!</y></x>later</item><item a="B"><x/>skip</item><item/></doc>"#;
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            xml.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let expected = r#"<out><v a="Aβ"></v><v a="西!"></v><v a="B"></v><v a=""></v></out>"#;
    for avt in ["{@a}{./* | ./text()}", "{@a}{./text()|./*}"] {
        for profile in [true, false] {
            let program = compiler_program(&sheet("1.0", avt), profile);
            let run = |control: &mut InvocationControl| {
                execute_program(&program, &source, "union", control)
            };
            let limited = |xdm_string_value_nodes, result_text_bytes| {
                InvocationControl::new(
                    CancellationToken::new(),
                    WorkLimits {
                        xdm_string_value_nodes,
                        result_text_bytes,
                        ..WorkLimits::unbounded()
                    },
                )
            };
            let bytes = "Aβ西!B".len();
            for (mut short, domain) in [
                (limited(8, bytes - 1), WorkDomain::ResultTextByte),
                (limited(7, bytes), WorkDomain::XdmStringValueNode),
            ] {
                let error = run(&mut short).unwrap_err();
                assert_eq!(error.code, "FXCT0002");
                assert_eq!(error.work_domain, Some(domain));
                let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 2);
                assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
            }
            let mut exact = limited(8, bytes);
            run(&mut exact).unwrap();
            assert_eq!(exact.consumed(WorkDomain::ResultTextByte), bytes);
            assert_eq!(exact.consumed(WorkDomain::XdmStringValueNode), 8);
            assert_eq!(
                execute_compiled_stylesheet_for_test(&program, &source, "union").unwrap(),
                expected
            );
        }
    }
}

#[test]
fn attribute_and_child_union_avt_rejects_other_arms_and_compositions() {
    for (version, avt) in [
        ("2.0", "{@a}{./*|./text()}"),
        ("1.0", "{@a}{./*|./text()|./b}"),
        ("1.0", "{@a}{./*|./node()}"),
        ("1.0", "{@a}{./*|./text()[1]}"),
        ("1.0", "{@a}{./*|./*}"),
        ("1.0", "{@p:a}{./*|./text()}"),
        ("1.0", "{@a}{./*|./text()}x"),
        ("1.0", "{@a}{./*|//text()}"),
    ] {
        let style = sheet(version, avt);
        let error = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031", "{avt}");
        assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn bounded_child_and_composite_avts_keep_unicode_names_in_the_ordinary_profile() {
    let source = Document::from_parsed(
        parse_document(
            "urn:unicode",
            r#"<doc><item id="B" 語="A">C<語>雪</語></item></doc>"#.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (avt, expected) in [
        ("{語}", "雪"),
        ("{@語}{@id}{text()}", "ABC"),
        ("{@id}{@語}{text()}", "BAC"),
        ("{@語}{./*|./text()}", "AC"),
    ] {
        let style = sheet("1.0", avt);
        let ordinary = compiler_program(&style, false);
        assert_eq!(
            execute_compiled_stylesheet_for_test(&ordinary, &source, "ordinary").unwrap(),
            format!(r#"<out><v a="{expected}"></v></out>"#)
        );
        let error = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031", "{avt}");
        assert_eq!(error.category, FailureCategory::Unsupported);
    }
}

fn check_prefixed_avt(avt: &str, xml: &str, expected: &str, bytes: usize, visits: usize) {
    let source = Document::from_parsed(
        parse_document(
            "urn:source",
            xml.as_bytes(),
            super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for profile in [true, false] {
        let program = compiler_program(&sheet("1.0", avt), profile);
        let run =
            |control: &mut InvocationControl| execute_program(&program, &source, "prefix", control);
        let limited = |xdm_string_value_nodes, result_text_bytes| {
            InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    xdm_string_value_nodes,
                    result_text_bytes,
                    ..WorkLimits::unbounded()
                },
            )
        };
        for (mut short, domain) in [
            (limited(visits, bytes - 1), WorkDomain::ResultTextByte),
            (limited(visits - 1, bytes), WorkDomain::XdmStringValueNode),
        ] {
            let error = run(&mut short).unwrap_err();
            assert_eq!(error.code, "FXCT0002");
            assert_eq!(error.work_domain, Some(domain));
            let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 1);
            assert_eq!(run(&mut cancelled).unwrap_err().code, "FXCT0001");
        }
        let mut exact = limited(visits, bytes);
        run(&mut exact).unwrap();
        assert_eq!(exact.consumed(WorkDomain::ResultTextByte), bytes);
        assert_eq!(exact.consumed(WorkDomain::XdmStringValueNode), visits);
        assert_eq!(
            execute_compiled_stylesheet_for_test(&program, &source, "prefix").unwrap(),
            expected
        );
    }
}

#[test]
fn prefixed_descendant_attribute_reads_the_first_visible_attribute_per_focus() {
    check_prefixed_avt(
        "q={.//g/h/i/@id}",
        r#"<doc xmlns:p="urn:p"><item><g><i id="skip"/></g><wrap><g><h><p:i id="skip"/><i p:id="skip"/><i id="雪&amp;"/></h></g></wrap><g><h><i id="later"/></h></g></item><item/><item><g><h><i id=""/><i id="skip"/></h></g></item></doc>"#,
        r#"<out><v a="q=雪&amp;"></v><v a="q="></v><v a="q="></v></out>"#,
        "q=雪&q=q=".len(),
        2,
    );
    for (version, avt) in [
        ("2.0", "q={.//g/h/i/@id}"),
        ("1.0", "{.//g/h/i/@id}"),
        ("1.0", "q={.//g/h/i/@id}x"),
        ("1.0", "q={.//g/i/@id}"),
        ("1.0", "q={.//g/h/i/j/@id}"),
        ("1.0", "q={.//g/h/i[1]/@id}"),
        ("1.0", "q={.//g/h/i/@p:id}"),
        ("1.0", "q={.//g/h/i/@語}"),
        ("1.0", "q={.//g/h/i/@*}"),
    ] {
        let style = sheet(version, avt);
        let err = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(err.code, "FXAR0031", "{avt}");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn escaped_prefix_before_child_text_is_literal_and_uses_only_direct_text() {
    let prefix = "x{@a: ";
    check_prefixed_avt(
        "x{{@a: {./text()}",
        r#"<doc><item a="wrong">β<!--split-->later</item><item><x>nested</x>雪</item><item><x>nested</x></item></doc>"#,
        r#"<out><v a="x{@a: β"></v><v a="x{@a: 雪"></v><v a="x{@a: "></v></out>"#,
        3 * prefix.len() + "β雪".len(),
        2,
    );
    for (version, avt) in [
        ("2.0", "x{{a{./text()}"),
        ("1.0", "x{{a{./text()}tail"),
        ("1.0", "x{{a{.//text()}"),
        ("1.0", "x{{a{./text()[1]}"),
        ("1.0", "x{{a{{b{./text()}"),
        ("1.0", "x{{a{.}"),
        ("1.0", "x{{a{@a}{./text()}"),
    ] {
        let style = sheet(version, avt);
        let err = selected(&[(PRINCIPAL, &style)]).unwrap_err();
        assert_eq!(err.code, "FXAR0031", "{avt}");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
}

#[test]
fn mixed_child_and_descendant_avt_selects_first_text_bearing_descendant() {
    let avt = "{a}: {.//b[text()]}{.//c} - {./@id}";
    check_prefixed_avt(
        avt,
        r#"<doc><item id="&amp;"><a>雪</a><a>later</a><b><z>skip</z></b><wrap><b>X<z>β</z></b><c>Y</c></wrap><b>later</b><c>later</c></item><item><b><!--skip--></b></item></doc>"#,
        r#"<out><v a="雪: XβY - &amp;"></v><v a=":  - "></v></out>"#,
        "雪: XβY - &:  - ".len(),
        9,
    );
    for (from, to) in [
        ("{a}", "{a/b}"),
        ("{a}", "{a|b}"),
        ("{a}", "{p:a}"),
        ("[text()]", "[1]"),
        ("[text()]", ""),
        ("{.//c}", "{.//c}{a}"),
        ("{./@id}", "{@id}"),
        (": ", "{{"),
        (" - ", ""),
        ("{a}", "{雪}"),
    ] {
        let xml = sheet("1.0", &avt.replace(from, to));
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{xml}"
        );
    }
    let capped = |n: usize| sheet("1.0", &avt.replace(": ", &"x".repeat(n + 2 - avt.len())));
    selected(&[(PRINCIPAL, &capped(4096))]).unwrap();
    for xml in [capped(4097), sheet("2.0", avt)] {
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
