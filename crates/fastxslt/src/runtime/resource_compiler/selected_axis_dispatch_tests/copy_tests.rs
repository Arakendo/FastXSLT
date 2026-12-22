//! Bounded selected shallow-copy integration and shared controls.
use super::composition::{controls, input};
use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
use crate::runtime::golden_runtime_experiment::execute_compiled_stylesheet_controlled_for_test as execute;

#[test]
fn selected_b32_empty_copy() {
    let source = input("<r a='A'><n x='X'><deep/></n>text<!--comment--><?pi data?></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:copy/><xsl:for-each select="r/@a"><xsl:copy/></xsl:for-each><xsl:for-each select="r"><xsl:apply-templates select="node()" mode="v"/></xsl:for-each><xsl:text>tail</xsl:text><xsl:for-each select="r/@a"><xsl:copy/></xsl:for-each></out><xsl:for-each select="r/@a"><xsl:copy/></xsl:for-each></xsl:template><xsl:template match="node()" mode="v"><xsl:copy/></xsl:template></xsl:stylesheet>"#
        );
        let expected = "<out a=\"A\"><n></n>text<!--comment--><?pi data?>tail</out>";
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, expected);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(
            execute(&compiled, &source, "measure", &mut measured).unwrap(),
            expected
        );
        for domain in [WorkDomain::ResultNode, WorkDomain::ResultTextByte] {
            let used = measured.consumed(domain);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::ResultNode => limits.result_nodes = limit,
                    WorkDomain::ResultTextByte => limits.result_text_bytes = limit,
                    _ => unreachable!(),
                }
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
        }
        assert!(
            execute(
                &compiled,
                &source,
                "active",
                &mut InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultNode, 1)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        controls(&compiled, &source, expected);
        for excluded in [
            r#"<xsl:copy use-attribute-sets="p:a"/>"#,
            r#"<xsl:copy><xsl:attribute name="a"/><xsl:attribute name="b"/></xsl:copy>"#,
            r#"<xsl:copy><xsl:attribute name="{@a}">x</xsl:attribute></xsl:copy>"#,
            r#"<xsl:copy><xsl:attribute name="a"><xsl:value-of select="."/></xsl:attribute></xsl:copy>"#,
            r#"<xsl:copy><xsl:attribute name="a" namespace="urn:a"/></xsl:copy>"#,
            r#"<xsl:copy copy-namespaces="no"/>"#,
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &style.replace("<xsl:copy/>", excluded))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[test]
fn selected_b32_copy_body() {
    let source = input("<r a='A'><n xmlns:p='urn:p' p:b='B'>text<!--c--><?pi data?></n></r>");
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><xsl:copy><out><xsl:apply-templates/></out></xsl:copy></xsl:template><xsl:template match="@*|node()"><xsl:copy><xsl:apply-templates select="@*|node()"/></xsl:copy></xsl:template></xsl:stylesheet>"#
        );
        let expected =
            "<out><r a=\"A\"><n xmlns:p=\"urn:p\" p:b=\"B\">text<!--c--><?pi data?></n></r></out>";
        let compiled = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(&compiled, &source, expected);
        assert!(
            execute(
                &compiled,
                &source,
                "active",
                &mut InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultNode, 2)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
        controls(&compiled, &source, expected);
        let kinds = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/"><out><xsl:for-each select="r/n"><xsl:for-each select="node()"><xsl:copy><xsl:text>ignored</xsl:text></xsl:copy></xsl:for-each></xsl:for-each><xsl:for-each select="r"><xsl:copy><xsl:if test="true()">selected</xsl:if></xsl:copy></xsl:for-each></out></xsl:template></xsl:stylesheet>"#
        );
        controls(
            &selected(&[(PRINCIPAL, &kinds)]).unwrap(),
            &source,
            "<out>text<!--c--><?pi data?><r>selected</r></out>",
        );
        let rejected = style.replace(
            "<xsl:copy>",
            "<xsl:copy><xsl:attribute name=\"bad\">no</xsl:attribute>",
        );
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
#[test]
fn copied_source_attribute_charges_utf8_before_retention() {
    let source = input("<r a='é水'/>");
    for (body, expected) in [
        (
            r#"<out><xsl:for-each select="r/@a"><xsl:copy/></xsl:for-each></out>"#,
            "<out a=\"é水\"></out>",
        ),
        (r#"<xsl:copy-of select="r"/>"#, "<r a=\"é水\"></r>"),
        (
            r#"<xsl:for-each select="r"><xsl:copy><xsl:attribute name="a">é水</xsl:attribute></xsl:copy></xsl:for-each>"#,
            "<r a=\"é水\"></r>",
        ),
        (
            r#"<out><xsl:copy><xsl:attribute name="a">é水</xsl:attribute></xsl:copy></out>"#,
            "<out a=\"é水\"></out>",
        ),
    ] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output omit-xml-declaration="yes"/><xsl:template match="/">{body}</xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        for limit in [0, 4, 5] {
            let mut limits = WorkLimits::unbounded();
            limits.result_text_bytes = limit;
            let mut control = InvocationControl::new(CancellationToken::new(), limits);
            let result = execute(&program, &source, "attribute", &mut control);
            if limit == 5 {
                assert_eq!(result.unwrap(), expected);
                assert_eq!(control.consumed(WorkDomain::ResultTextByte), 5);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 0);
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

#[test]
fn shallow_copy_static_attribute_respects_source_kind() {
    let source = input("<r a='source'><n a='old'><deep/></n>text<!--c--><?pi body?></r>");
    let copy = r#"<xsl:copy><xsl:attribute name="a">new</xsl:attribute></xsl:copy>"#;
    for version in ["1.0", "2.0", "3.0"] {
        let style = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">
            <xsl:output omit-xml-declaration="yes"/>
            <xsl:template match="/"><out>
            <xsl:for-each select="r/@a">{copy}</xsl:for-each>
            <xsl:for-each select="r"><xsl:for-each select="node()">{copy}</xsl:for-each></xsl:for-each>
            </out></xsl:template></xsl:stylesheet>"#
        );
        let program = selected(&[(PRINCIPAL, &style)]).unwrap();
        controls(
            &program,
            &source,
            r#"<out a="source"><n a="new"></n>text<!--c--><?pi body?></out>"#,
        );
    }
}

fn copy_sets_sheet(names: &str, body: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output omit-xml-declaration="yes"/>
    <xsl:attribute-set name="base"><xsl:attribute name="k">é</xsl:attribute></xsl:attribute-set>
    <xsl:attribute-set name="derived" use-attribute-sets="base"/>
    <xsl:attribute-set name="other"><xsl:attribute name="k">水</xsl:attribute></xsl:attribute-set>
    <xsl:template match="/"><out><xsl:copy use-attribute-sets="{names}">{body}</xsl:copy>
    <xsl:for-each select="r"><xsl:copy use-attribute-sets="{names}">{body}</xsl:copy></xsl:for-each>
    </out></xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn selected_copy_sets_link_before_explicit_attributes_and_charge_only_retained_values() {
    let source = input("<r k='source'/>");
    for (names, body, value) in [
        ("derived", "", "é"),
        ("base&#x9;derived other", "", "水"),
        ("other derived", "", "é"),
        (
            "other derived",
            "<xsl:attribute name='k'>x</xsl:attribute>",
            "x",
        ),
    ] {
        let sheet = copy_sets_sheet(names, body);
        let program = selected(&[(PRINCIPAL, &sheet)]).unwrap();
        let ordinary = compiler_program(&sheet, false);
        let expected = format!(r#"<out k="{value}"><r k="{value}"></r></out>"#);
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
        let total = 2 * value.len();
        for result_text_bytes in [0, total - 1, total] {
            let mut control = InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    result_text_bytes,
                    ..WorkLimits::unbounded()
                },
            );
            let result = execute(&program, &source, "retention", &mut control);
            if result_text_bytes == total {
                assert_eq!(result.unwrap(), expected);
                assert_eq!(control.consumed(WorkDomain::ResultTextByte), total);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 0);
        assert!(
            execute(&program, &source, "cancel", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        controls(&program, &source, &expected);
    }
}

#[test]
fn selected_copy_sets_distinguish_missing_from_unsupported() {
    let error = selected(&[(PRINCIPAL, &copy_sets_sheet("missing", ""))]).unwrap_err();
    assert_eq!(error.code, "XTSE0710");
    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    for (names, body) in [
        ("", ""),
        ("base other base other", ""),
        ("p:base", ""),
        ("{@a}", ""),
        ("base", "text"),
        ("base", "<xsl:attribute name='a'/><xsl:attribute name='b'/>"),
        (
            "base",
            "<xsl:attribute name='a'><xsl:value-of select='.'/></xsl:attribute>",
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &copy_sets_sheet(names, body))])
                .unwrap_err()
                .code,
            "FXAR0031"
        );
    }
}

#[test]
fn selected_b40_subtree_attribute_iteration_keeps_self_and_descendant_attributes() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output omit-xml-declaration="yes"/>
        <xsl:template match="/"><out><xsl:for-each select="r/item/descendant-or-self::*/@*"><xsl:copy/></xsl:for-each></out></xsl:template>
    </xsl:stylesheet>"#;
    let source = input(
        "<r skip='root'><item a='A'><n><deep b='B'/></n></item><other skip='sibling'/><item c='C'/></r>",
    );
    let program = selected(&[(PRINCIPAL, sheet)]).unwrap();
    controls(&program, &source, r#"<out a="A" b="B" c="C"></out>"#);
    controls(&program, &input("<r><item>text</item></r>"), "<out></out>");
    let focus = sheet.replace(
        "<xsl:copy/>",
        r#"<xsl:value-of select="position()"/>/<xsl:value-of select="last()"/>:<xsl:value-of select="."/>;"#,
    );
    controls(
        &selected(&[(PRINCIPAL, &focus)]).unwrap(),
        &source,
        "<out>1/3:A;2/3:B;3/3:C;</out>",
    );
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("r/item", "r/*"),
        sheet.replace("r/item", "r/sub/item"),
        sheet.replace("r/item", "r/ítém"),
        sheet.replace("descendant-or-self", "descendant"),
        sheet.replace("@*", "@a"),
        sheet.replace("<xsl:copy/>", "<xsl:sort/><xsl:copy/>"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &excluded)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn identity_copy_attaches_attributes_before_child_dispatch() {
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output omit-xml-declaration="yes"/>
    <xsl:template match="/"><out><xsl:apply-templates/></out></xsl:template>
    <xsl:template match="node()"><xsl:copy><xsl:copy-of select="@*"/><xsl:apply-templates select="node()"/></xsl:copy></xsl:template>
    </xsl:stylesheet>"#;
    let source =
        input("<r a='é'><n xmlns:p='urn:p' p:b='水'>text<!--c--><?pi data?></n><empty/></r>");
    let expected = r#"<out><r a="é"><n xmlns:p="urn:p" p:b="水">text<!--c--><?pi data?></n><empty></empty></r></out>"#;
    let program = selected(&[(PRINCIPAL, style)]).unwrap();
    let ordinary = compiler_program(style, false);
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
    let mut cancel =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 1);
    assert!(
        execute(&program, &source, "cancel", &mut cancel)
            .unwrap_err()
            .contains("FXCT0001")
    );
    controls(&program, &source, expected);
    for (old, new) in [
        ("1.0", "2.0"),
        ("@*", "@a"),
        ("<xsl:copy-of", "text<xsl:copy-of"),
        ("<xsl:copy>", "<xsl:copy xml:space='preserve'>"),
        (r#"match="node()""#, r#"match="node()" name="n""#),
        (r#"select="node()""#, r#"select="node()" mode="m""#),
        (r#"select="node()""#, r#"select="*""#),
    ] {
        let xml = style.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}

#[test]
fn root_dispatch_tree_copy_preserves_nodes_and_charges_both_stages() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output omit-xml-declaration="yes"/>
    <xsl:template match="/">
        <xsl:variable name="tree"> <xsl:apply-templates/> </xsl:variable>
        <wrapper><xsl:copy-of select="$tree"/></wrapper>
    </xsl:template>
    <xsl:template match="*|@*|comment()|processing-instruction()|text()">
        <xsl:copy><xsl:apply-templates select="*|@*|comment()|processing-instruction()|text()"/></xsl:copy>
    </xsl:template></xsl:stylesheet>"#;
    let source = input("<r a='A'>t<!--c--><?p q?></r>");
    let expected = r#"<wrapper><r a="A">t<!--c--><?p q?></r></wrapper>"#;
    for profile in [true, false] {
        let program = compiler_program(sheet, profile);
        let run = |control: &mut InvocationControl| execute(&program, &source, "dispatch", control);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(run(&mut measured).unwrap(), expected);
        assert_eq!(measured.consumed(WorkDomain::XdmNode), 5);
        for domain in [
            WorkDomain::XdmNode,
            WorkDomain::ResultNode,
            WorkDomain::ResultTextByte,
        ] {
            let used = measured.consumed(domain);
            assert!(used >= 5);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                match domain {
                    WorkDomain::XdmNode => limits.xdm_nodes = limit,
                    WorkDomain::ResultNode => limits.result_nodes = limit,
                    WorkDomain::ResultTextByte => limits.result_text_bytes = limit,
                    _ => unreachable!(),
                }
                let outcome = run(&mut InvocationControl::new(
                    CancellationToken::new(),
                    limits,
                ));
                if limit == used {
                    assert_eq!(outcome.unwrap(), expected);
                } else {
                    assert!(outcome.unwrap_err().contains("FXCT0002"));
                }
            }
            let mut cancel = InvocationControl::unbounded().cancelling_on_charge(domain, 4);
            assert!(run(&mut cancel).unwrap_err().contains("FXCT0001"));
        }
        controls(&program, &source, expected);
    }
    for (old, new) in [
        ("1.0", "2.0"),
        (r#"match="/""#, r#"match="r""#),
        ("<wrapper>", "<wrapper>text"),
        ("$tree", "$other"),
        ("<xsl:apply-templates/>", "<xsl:apply-templates mode='m'/>"),
        ("<xsl:variable ", "<xsl:variable xml:space='preserve' "),
        (
            "<xsl:apply-templates/>",
            "<xsl:apply-templates/><xsl:apply-templates/>",
        ),
        (
            "<xsl:output",
            "<xsl:variable name='global' select='1'/><xsl:output",
        ),
    ] {
        let other = sheet.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &other)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn local_literal_string_read_does_not_prove_copy_eligibility() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output omit-xml-declaration="yes"/>
      <xsl:template match="row"><out>
        <xsl:variable name="fragment"><box><xsl:value-of select="v"/></box></xsl:variable>
        <xsl:value-of select="$fragment"/>
      </out></xsl:template>
    </xsl:stylesheet>"#;
    let source = input("<row><v>雪<b>!</b></v><v>later</v></row>");
    for profile in [true, false] {
        let program = compiler_program(sheet, profile);
        let expected = "<out>雪!</out>";
        controls(&program, &source, expected);
        // No child candidates to visit in the empty source.
        assert_eq!(
            execute(
                &program,
                &input("<row/>"),
                "empty",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "<out></out>"
        );
        let run = |control: &mut InvocationControl| execute(&program, &source, "fragment", control);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(run(&mut measured).unwrap(), expected);
        for domain in [WorkDomain::XdmNode, WorkDomain::ResultTextByte] {
            let used = measured.consumed(domain);
            assert!(used > 0);
            let limited = |count| {
                let mut limits = WorkLimits::unbounded();
                if domain == WorkDomain::XdmNode {
                    limits.xdm_nodes = count;
                } else {
                    limits.result_text_bytes = count;
                }
                InvocationControl::new(CancellationToken::new(), limits)
            };
            assert!(
                run(&mut limited(used - 1))
                    .unwrap_err()
                    .contains("FXCT0002")
            );
            assert!(
                run(&mut InvocationControl::unbounded().cancelling_on_charge(domain, 0))
                    .unwrap_err()
                    .contains("FXCT0001")
            );
            assert_eq!(run(&mut limited(used)).unwrap(), expected);
        }
    }
    for (old, new) in [
        (
            "value-of select=\"$fragment\"",
            "copy-of select=\"$fragment\"",
        ),
        ("$fragment", "$other"),
        ("<box>", "<box id='n'>"),
        ("select=\"v\"", "select=\"v/b\""),
        ("match=\"row\"", "match=\"*\""),
        ("<xsl:stylesheet ", "<xsl:stylesheet xml:space='preserve' "),
    ] {
        let changed = sheet.replace(old, new);
        assert_eq!(
            selected(&[(PRINCIPAL, &changed)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{new}"
        );
    }
}
