use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

fn static_sets(version: &str, sets: &str) -> Document {
    document("urn:selected-sets", format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:attribute-set name="a"><xsl:attribute name="color">red</xsl:attribute><xsl:attribute name="empty"/></xsl:attribute-set><xsl:attribute-set name="b"><xsl:attribute name="color">blue</xsl:attribute></xsl:attribute-set><xsl:template match="/"><xsl:element name="test" namespace="urn:test" use-attribute-sets="{sets}">body</xsl:element></xsl:template></xsl:stylesheet>"#).as_bytes())
}

#[test]
fn selected_static_attribute_sets_preserve_shared_order_namespaces_and_charges() {
    let source = document("urn:source", b"<r/>");
    for sets in ["a b", "b a"] {
        let baseline = compiler::compile_stylesheet(&static_sets("1.0", sets)).unwrap();
        let mut reference = InvocationControl::unbounded();
        let expected = execute(&baseline, &source, "same", &mut reference).unwrap();
        assert!(expected.contains("empty=\"\""));
        assert!(expected.contains("xmlns=\"urn:test\""));
        assert!(expected.contains(if sets == "a b" {
            "color=\"blue\""
        } else {
            "color=\"red\""
        }));
        for version in ["1.0", "2.0", "3.0"] {
            let style = static_sets(version, sets);
            let program =
                compile(&style, Edition::Legacy, &mut InvocationControl::unbounded()).unwrap();
            drop(style);
            let mut actual = InvocationControl::unbounded();
            assert_eq!(
                execute(&program, &source, "same", &mut actual).unwrap(),
                expected
            );
            for domain in [
                WorkDomain::XsltInstruction,
                WorkDomain::ResultNode,
                WorkDomain::ResultTextByte,
            ] {
                assert_eq!(actual.consumed(domain), reference.consumed(domain));
            }
            let required = actual.consumed(WorkDomain::ResultTextByte);
            assert!(required > 0);
            let mut limits = WorkLimits::unbounded();
            limits.result_text_bytes = required;
            assert_eq!(
                execute(
                    &program,
                    &source,
                    "exact",
                    &mut InvocationControl::new(CancellationToken::new(), limits)
                )
                .unwrap(),
                expected
            );
            limits.result_text_bytes -= 1;
            assert!(
                execute(
                    &program,
                    &source,
                    "short",
                    &mut InvocationControl::new(CancellationToken::new(), limits)
                )
                .unwrap_err()
                .contains("FXCT0002")
            );
            let mut cancelled =
                InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultNode, 0);
            assert!(
                execute(&program, &source, "cancel", &mut cancelled)
                    .unwrap_err()
                    .contains("FXCT0001")
            );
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
    }
}

#[test]
fn selected_static_sets_preserve_missing_set_diagnostics_and_guard_dynamic_content() {
    let reference = compiler::compile_stylesheet(&static_sets("1.0", "missing")).unwrap_err();
    for version in ["1.0", "2.0", "3.0"] {
        let Err(StrictPreprocessingFailure::Compile(error)) = compile(
            &static_sets(version, "missing"),
            Edition::Legacy,
            &mut InvocationControl::unbounded(),
        ) else {
            panic!("undefined set must fail")
        };
        assert_eq!(error.code, reference.code);
        assert_eq!(error.category, reference.category);
        assert_eq!(error.location.resource, reference.location.resource);
    }
    for content in [
        r#"<xsl:attribute-set name="a" use-attribute-sets="b c"/>"#,
        r#"<xsl:attribute-set name="a"><xsl:attribute name="x"><xsl:value-of select="."/></xsl:attribute></xsl:attribute-set>"#,
        r#"<xsl:attribute-set name="a"><xsl:attribute name="{@name}">x</xsl:attribute></xsl:attribute-set>"#,
    ] {
        let style = document("urn:guarded-sets", format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="2.0">{content}<xsl:template match="/"/></xsl:stylesheet>"#).as_bytes());
        let Err(StrictPreprocessingFailure::Compile(error)) =
            compile(&style, Edition::Legacy, &mut InvocationControl::unbounded())
        else {
            panic!("must stay guarded")
        };
        assert_eq!(error.code, "FXAR0031");
    }
}

fn style(version: &str, name: &str, extras: &str) -> Document {
    document("urn:computed-selected", format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:result" version="{version}"><xsl:output method="xml" omit-xml-declaration="yes"/><xsl:template match="r"><xsl:element name="{name}" {extras}><xsl:text>body</xsl:text></xsl:element></xsl:template></xsl:stylesheet>"#).as_bytes())
}

#[test]
fn selected_attribute_element_names_preserve_shared_results_failures_and_charges() {
    let baseline = compiler::compile_stylesheet(&style("1.0", "{@x}", "")).unwrap();
    for xml in [
        "<r x='ok'/>",
        "<r x='p:ok'/>",
        "<r/>",
        "<r x='bad name'/>",
        "<r x='missing:ok'/>",
    ] {
        let source = document("urn:source", xml.as_bytes());
        let mut reference_control = InvocationControl::unbounded();
        let reference = execute(&baseline, &source, "same-request", &mut reference_control);
        for version in ["1.0", "2.0", "3.0"] {
            let program = compile(
                &style(version, "{@x}", ""),
                Edition::Legacy,
                &mut InvocationControl::unbounded(),
            )
            .unwrap();
            let mut actual_control = InvocationControl::unbounded();
            let actual = execute(&program, &source, "same-request", &mut actual_control);
            match (&reference, actual) {
                (Ok(expected), Ok(actual)) => assert_eq!(&actual, expected),
                (Err(expected), Err(actual)) => {
                    assert_eq!(&actual, expected);
                }
                (expected, actual) => panic!("parity failure: {expected:?} / {actual:?}"),
            }
            for domain in [
                WorkDomain::XPathNodeVisit,
                WorkDomain::XsltInstruction,
                WorkDomain::ResultNode,
                WorkDomain::ResultTextByte,
            ] {
                assert_eq!(
                    actual_control.consumed(domain),
                    reference_control.consumed(domain)
                );
            }
        }
    }
}

#[test]
fn selected_attribute_element_names_preserve_control_limits_and_reuse() {
    check_name_controls(&style("2.0", "{@x}", ""));
}

fn check_name_controls(sheet: &Document) {
    let program = compile(sheet, Edition::Legacy, &mut InvocationControl::unbounded()).unwrap();
    let source = document("urn:source", b"<r x='ok'/>");
    let mut measure = InvocationControl::unbounded();
    let expected = execute(&program, &source, "measure", &mut measure).unwrap();
    let required = measure.consumed(WorkDomain::ResultNode);
    assert!(required > 0);
    let mut limits = WorkLimits::unbounded();
    limits.result_nodes = required;
    assert_eq!(
        execute(
            &program,
            &source,
            "exact",
            &mut InvocationControl::new(CancellationToken::new(), limits)
        )
        .unwrap(),
        expected
    );
    limits.result_nodes -= 1;
    assert!(
        execute(
            &program,
            &source,
            "short",
            &mut InvocationControl::new(CancellationToken::new(), limits)
        )
        .unwrap_err()
        .contains("FXCT0002")
    );
    let mut cancelled =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultNode, 1);
    assert!(
        execute(&program, &source, "cancel", &mut cancelled)
            .unwrap_err()
            .contains("FXCT0001")
    );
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
fn selected_computed_name_admission_does_not_open_general_avts() {
    for name in [
        "{@p:x}",
        "{@x[1]}",
        "{name()}",
        "prefix{@x}",
        "{$name}",
        "{child/@x}",
    ] {
        assert!(
            compile(
                &style("1.0", name, ""),
                Edition::Legacy,
                &mut InvocationControl::unbounded()
            )
            .is_err(),
            "{name}"
        );
    }
    for extras in [r#"namespace="urn:other""#, r#"use-attribute-sets="s""#] {
        assert!(
            compile(
                &style("1.0", "{@x}", extras),
                Edition::Legacy,
                &mut InvocationControl::unbounded()
            )
            .is_err()
        );
    }
    assert!(
        compile(
            &style("3.0", "{@x}", ""),
            Edition::Modern,
            &mut InvocationControl::unbounded()
        )
        .is_err()
    );
}

#[test]
fn selected_explicit_namespace_supplies_static_prefixed_element_name() {
    let source = document("urn:source", b"<r/>");
    for (name, uri) in [
        ("p:n", "urn:result"),
        ("p:n", "urn:override"),
        ("fresh:n", "urn:override"),
    ] {
        let extras = format!(r#"namespace="{uri}""#);
        let baseline = compiler::compile_stylesheet(&style("1.0", name, &extras)).unwrap();
        let expected = execute(
            &baseline,
            &source,
            "same",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        let prefix = name.split_once(':').unwrap().0;
        assert_eq!(
            expected,
            format!(r#"<{name} xmlns:{prefix}="{uri}">body</{name}>"#)
        );
        for version in ["1.0", "2.0", "3.0"] {
            let sheet = style(version, name, &extras);
            let compiled =
                compile(&sheet, Edition::Legacy, &mut InvocationControl::unbounded()).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source,
                    "same",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            check_name_controls(&sheet);
        }
    }
    for (name, extras) in [
        ("q:n", ""),
        ("q:n", "namespace=''"),
        ("q:n", "namespace='{@u}'"),
        ("q:n", "namespace='http://www.w3.org/XML/1998/namespace'"),
        ("q:n", "namespace='http://www.w3.org/2000/xmlns/'"),
        ("xml:n", "namespace='urn:x'"),
        ("xmlns:n", "namespace='urn:x'"),
        ("q:n:x", "namespace='urn:x'"),
        ("q:{@x}", "namespace='urn:x'"),
        ("p:n", "namespace='urn:x' use-attribute-sets='s'"),
    ] {
        assert!(
            compile(
                &style("1.0", name, extras),
                Edition::Legacy,
                &mut InvocationControl::unbounded()
            )
            .is_err(),
            "{name} {extras}"
        );
    }
    assert!(
        compile(
            &style("3.0", "p:n", "namespace='urn:x'"),
            Edition::Modern,
            &mut InvocationControl::unbounded()
        )
        .is_err()
    );
}

#[test]
fn selected_static_element_uses_nearest_stylesheet_binding_only() {
    let source = document("urn:source", br#"<r xmlns:p="urn:source"/>"#);
    for version in ["1.0", "2.0", "3.0"] {
        for (name, extras, expected) in [
            ("p:n", "", r#"<p:n xmlns:p="urn:result">body</p:n>"#),
            (
                "p:n",
                "xmlns:p='urn:local'",
                r#"<p:n xmlns:p="urn:local">body</p:n>"#,
            ),
            (
                "q:n",
                "xmlns:q='urn:other' xmlns='urn:default'",
                r#"<q:n xmlns:q="urn:other">body</q:n>"#,
            ),
        ] {
            let sheet = style(version, name, extras);
            let program =
                compile(&sheet, Edition::Legacy, &mut InvocationControl::unbounded()).unwrap();
            assert_eq!(
                execute(
                    &program,
                    &source,
                    "bound",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            check_name_controls(&sheet);
        }
    }
    for (name, extras) in [
        ("q:n", "xmlns='urn:default'"),
        ("p:n", "namespace=''"),
        ("p:n", "use-attribute-sets='s'"),
        ("xml:n", ""),
        ("p:é", ""),
    ] {
        assert!(
            compile(
                &style("1.0", name, extras),
                Edition::Legacy,
                &mut InvocationControl::unbounded()
            )
            .is_err(),
            "{name} {extras}"
        );
    }
    assert!(
        compile(
            &style("3.0", "p:n", ""),
            Edition::Modern,
            &mut InvocationControl::unbounded()
        )
        .is_err()
    );
}

#[test]
fn selected_literal_attribute_sets_keep_order_and_explicit_overrides() {
    let source = document("urn:source", b"<r/>");
    let sheet = |version: &str, names: &str| {
        document("urn:literal-sets", format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:attribute-set name="a"><xsl:attribute name="color">red</xsl:attribute><xsl:attribute name="size">small</xsl:attribute></xsl:attribute-set>
        <xsl:attribute-set name="b"><xsl:attribute name="color">blue</xsl:attribute></xsl:attribute-set>
        <xsl:template match="/"><out xsl:use-attribute-sets="{names}" size="large">body</out></xsl:template>
    </xsl:stylesheet>"#).as_bytes())
    };
    for (names, color) in [(" a&#x9;b&#xA; ", "blue"), ("b a", "red")] {
        let reference = compiler::compile_stylesheet(&sheet("1.0", names)).unwrap();
        let expected = execute(
            &reference,
            &source,
            "same",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        assert!(expected.contains(&format!(r#"color="{color}""#)));
        assert!(expected.contains(r#"size="large""#));
        assert!(!expected.contains("small") && !expected.contains("use-attribute-sets"));
        for version in ["1.0", "2.0", "3.0"] {
            let style = sheet(version, names);
            let compiled =
                compile(&style, Edition::Legacy, &mut InvocationControl::unbounded()).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &source,
                    "same",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            check_name_controls(&style);
        }
    }
    let reference = compiler::compile_stylesheet(&sheet("1.0", "missing")).unwrap_err();
    for names in ["missing", " ", "p:s", "{name()}", "a,b"] {
        let Err(StrictPreprocessingFailure::Compile(error)) = compile(
            &sheet("1.0", names),
            Edition::Legacy,
            &mut InvocationControl::unbounded(),
        ) else {
            panic!("invalid or guarded name: {names}")
        };
        if names == "missing" {
            assert_eq!(error.code, reference.code);
            assert_eq!(error.category, reference.category);
        } else {
            assert_eq!(error.code, "FXAR0031");
        }
        assert_eq!(error.location.resource, "urn:literal-sets");
    }
    assert!(
        compile(
            &sheet("3.0", "a"),
            Edition::Modern,
            &mut InvocationControl::unbounded()
        )
        .is_err()
    );
}

fn leading_style(version: &str, body: &str) -> Document {
    document("urn:leading", format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
        <xsl:output method="xml" omit-xml-declaration="yes"/>
        <xsl:attribute-set name="defaults"><xsl:attribute name="a">old</xsl:attribute></xsl:attribute-set>
        <xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#).as_bytes())
}

#[test]
fn leading_static_attributes_override_sets_and_preserve_body() {
    let source = document("urn:source", b"<r/>");
    let content =
        r#"<xsl:attribute name="a">new</xsl:attribute><xsl:attribute namespace="" name="b"/>body"#;
    for body in [
        format!(r#"<out xsl:use-attribute-sets="defaults">{content}</out>"#),
        format!(r#"<xsl:element name="out" use-attribute-sets="defaults">{content}</xsl:element>"#),
    ] {
        let ordinary = compiler::compile_stylesheet(&leading_style("1.0", &body)).unwrap();
        let expected = execute(
            &ordinary,
            &source,
            "ordinary",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        assert_eq!(expected, r#"<out a="new" b="">body</out>"#);
        for version in ["1.0", "2.0", "3.0"] {
            let style = leading_style(version, &body);
            let program =
                compile(&style, Edition::Legacy, &mut InvocationControl::unbounded()).unwrap();
            assert_eq!(
                execute(
                    &program,
                    &source,
                    "selected",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            check_name_controls(&style);
        }
    }
}

#[test]
fn leading_attribute_bytes_are_charged_once_before_retention() {
    let source = document("urn:source", b"<r/>");
    for body in [
        "<out><xsl:attribute name='a'>é中</xsl:attribute></out>",
        "<xsl:element name='out'><xsl:attribute name='a'>é中</xsl:attribute></xsl:element>",
    ] {
        let program = compile(
            &leading_style("1.0", body),
            Edition::Legacy,
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        for cap in [4, 5] {
            let mut limits = WorkLimits::unbounded();
            limits.result_text_bytes = cap;
            let mut control = InvocationControl::new(CancellationToken::new(), limits);
            let result = execute(&program, &source, "limits", &mut control);
            if cap == 4 {
                assert!(result.unwrap_err().contains("FXCT0002"));
            } else {
                assert_eq!(control.consumed(WorkDomain::ResultTextByte), 5);
                assert!(result.unwrap().contains(r#"a="é中""#));
            }
        }
    }
}

#[test]
fn leading_attributes_exclude_recovery_and_dynamic_shapes() {
    use std::fmt::Write;

    let attr = "<xsl:attribute name='a'>ok</xsl:attribute>";
    let mut group = String::new();
    for i in 0..8 {
        write!(group, "<xsl:attribute name='n{i}'/>").unwrap();
    }
    let check = |body: &str, edition| {
        compile(
            &leading_style("1.0", body),
            edition,
            &mut InvocationControl::unbounded(),
        )
    };
    let Err(StrictPreprocessingFailure::Compile(error)) =
        check("<out><xsl:attribute name='xmlns'/></out>", Edition::Legacy)
    else {
        panic!("reserved attribute must fail")
    };
    assert_eq!(error.code, "XTDE0855");
    check(&format!("<out>{group}</out>"), Edition::Legacy).unwrap();
    assert!(check(&format!("<out>{attr}</out>"), Edition::Modern).is_err());
    for body in [
        format!("<out>{group}{attr}</out>"),
        format!("<out>{attr}{attr}</out>"),
        format!("<out a='first'>{attr}</out>"),
        format!("<out>body{attr}</out>"),
        format!("<out xml:space='preserve'> {attr}</out>"),
        format!("<xsl:element name='{{@x}}'>{attr}</xsl:element>"),
        "<out><xsl:attribute name='a' namespace='urn:x'/></out>".to_owned(),
        "<out><xsl:attribute name='{@x}'/></out>".to_owned(),
        "<out><xsl:attribute name='a'><xsl:value-of select='.'/></xsl:attribute></out>".to_owned(),
    ] {
        let Err(StrictPreprocessingFailure::Compile(error)) = check(&body, Edition::Legacy) else {
            panic!("{body}")
        };
        assert_eq!(error.code, "FXAR0031", "{body}");
    }
}

const ALIAS: &str = r#"<t:namespace-alias stylesheet-prefix="a" result-prefix="t"/>"#;
fn alias_sheet(before: &str, body: &str, after: &str) -> String {
    format!(
        r#"<t:stylesheet version="1.0" xmlns:t="http://www.w3.org/1999/XSL/Transform"
        xmlns:a="urn:source" xmlns:b="urn:other" exclude-result-prefixes="b">
        <t:output omit-xml-declaration="yes"/>{before}
        <t:template match="/">{body}</t:template>{after}
        </t:stylesheet>"#
    )
}

#[test]
fn standalone_namespace_alias_rewrites_only_literal_names_in_its_program() {
    let source = document("urn:source", b"<r/>");
    let body = r#"<a:variable name="foo">text</a:variable>"#;
    let bound = format!(r#"<t:variable xmlns:t="{XSLT_NAMESPACE}" name="foo">text</t:variable>"#);
    for (before, after, expected) in [
        (ALIAS, "", bound.as_str()),
        ("", ALIAS, bound.as_str()),
        (
            "",
            "",
            r#"<a:variable xmlns:a="urn:source" name="foo">text</a:variable>"#,
        ),
    ] {
        let style = document("urn:style", alias_sheet(before, body, after).as_bytes());
        let ordinary = compiler::compile_stylesheet(&style).unwrap();
        let selected =
            compile(&style, Edition::Legacy, &mut InvocationControl::unbounded()).unwrap();
        for program in [&ordinary, &selected] {
            assert_eq!(
                execute(
                    program,
                    &source,
                    "alias",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        check_name_controls(&style);
    }
}

#[test]
fn standalone_namespace_alias_guards_rewrite_boundaries() {
    let base = alias_sheet(ALIAS, "<a:item/>", "");
    for sheet in [
        alias_sheet(ALIAS, "<a:item/>", ALIAS),
        alias_sheet(ALIAS, "<a:item><a:n/></a:item>", ""),
        alias_sheet(ALIAS, "<a:item name='{@x}'/>", ""),
        alias_sheet(ALIAS, "<t:element name='a:item'/>", ""),
        alias_sheet(ALIAS, "<a:item xmlns:q='urn:other'/>", ""),
        alias_sheet(ALIAS, "<a:item/>", "<t:variable name='v' select='1'/>"),
        base.replace("xmlns:b=\"urn:other\"", "xmlns:b=\"urn:source\""),
        base.replace("stylesheet-prefix=\"a\"", "stylesheet-prefix=\"#default\""),
        base.replace("result-prefix=\"t\"", "result-prefix=\"b\""),
        base.replace("result-prefix=\"t\"", "result-prefix=\"xsl\""),
        base.replace("version=\"1.0\"", "version=\"2.0\""),
    ] {
        let style = document("urn:guard", sheet.as_bytes());
        let Err(StrictPreprocessingFailure::Compile(error)) =
            compile(&style, Edition::Legacy, &mut InvocationControl::unbounded())
        else {
            panic!("{sheet}")
        };
        assert_eq!(error.code, "FXAR0031", "{sheet}");
    }
}

#[test]
fn local_exclusion_is_sibling_scoped_and_keeps_required_namespaces() {
    let source = document("urn:source", b"<r/>");
    let body = r#"<a:left t:exclude-result-prefixes="b">L</a:left><a:right t:exclude-result-prefixes="c">R</a:right><a:keep t:exclude-result-prefixes="a"/>"#;
    for alias in ["", ALIAS] {
        let sheet = alias_sheet("", body, alias).replacen(
            r#"exclude-result-prefixes="b">"#,
            r#"xmlns:c="urn:third">"#,
            1,
        );
        let style = document("urn:style", sheet.as_bytes());
        let ordinary = compiler::compile_stylesheet(&style).unwrap();
        let program =
            compile(&style, Edition::Legacy, &mut InvocationControl::unbounded()).unwrap();
        let result = execute(
            &program,
            &source,
            "selected",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        assert_eq!(
            result,
            execute(
                &ordinary,
                &source,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap()
        );
        assert!(!result.contains("exclude-result-prefixes"));
        let (left, rest) = result.split_once(">L</").unwrap();
        let (right, keep) = rest.split_once(">R</").unwrap();
        assert!(
            left.contains("urn:third") && !left.contains("urn:other"),
            "{left}"
        );
        assert!(
            right.contains("urn:other") && !right.contains("urn:third"),
            "{right}"
        );
        assert!(
            keep.contains(if alias.is_empty() {
                "urn:source"
            } else {
                XSLT_NAMESPACE
            }),
            "{keep}"
        );
        check_name_controls(&style);
    }
}

#[test]
fn local_exclusion_stays_single_bound_and_text_only() {
    for attr in ["#all", "#default", "a b", "xml", "unknown", "{@a}", ""] {
        let body = format!(r#"<a:item t:exclude-result-prefixes="{attr}"/>"#);
        for alias in ["", ALIAS] {
            let style = document("urn:style", alias_sheet(alias, &body, "").as_bytes());
            let Err(StrictPreprocessingFailure::Compile(error)) =
                compile(&style, Edition::Legacy, &mut InvocationControl::unbounded())
            else {
                panic!("{body}")
            };
            assert_eq!(error.code, "FXAR0031");
        }
    }
    for body in [
        "<a:item t:exclude-result-prefixes='a'><a:n/></a:item>",
        "<a:item t:exclude-result-prefixes='a' exclude-result-prefixes='b'/>",
    ] {
        let style = document("urn:style", alias_sheet("", body, "").as_bytes());
        assert!(compile(&style, Edition::Legacy, &mut InvocationControl::unbounded()).is_err());
    }
}
