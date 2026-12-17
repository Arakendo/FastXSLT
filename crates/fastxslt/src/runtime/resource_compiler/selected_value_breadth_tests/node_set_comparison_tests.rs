//! Bounded filtered source-node comparisons through the shared evaluator.
use super::*;

fn comparison(version: &str, expression: &str) -> Result<StylesheetProgram, ExecutionFailure> {
    let xml = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="doc"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
    );
    selected(&[(PRINCIPAL, &xml)])
}

#[test]
fn selected_b22_filtered_node_set_comparisons() {
    let source = Document::from_parsed(parse_document("urn:comparison", "<doc><j a='x'>first</j><j a='x'>second</j><j a='y'>first</j><j a='z'>雪</j><j a='q'>雪</j><j xmlns='urn:no' a='n'>first</j><j xmlns:p='urn:p' p:a='n'>first</j><j a=''>empty</j></doc>".as_bytes(), super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("j[@a='x'] = j[@a='x']", "true"),
            ("j[@a='x'] != j[@a='x']", "true"),
            ("j[@a='x'] = j[@a='y']", "true"),
            ("j[@a='x'] != j[@a='y']", "true"),
            ("j[@a='y'] != j[@a='y']", "false"),
            ("j[@a='z'] = j[@a='q']", "true"),
            ("j[@a='missing'] = j[@a='missing']", "false"),
            ("j[@a='missing'] != j[@a='x']", "false"),
            ("j[@a='x'] != j[@a='missing']", "false"),
            ("j[@a='n'] = j[@a='y']", "false"),
            ("j[@a=''] = j[@a='']", "true"),
        ] {
            let compiled = comparison(version, expression).unwrap();
            let mut measured = InvocationControl::unbounded();
            assert_eq!(
                execute(&compiled, &source, "compare", &mut measured).unwrap(),
                expected,
                "{version}: {expression}"
            );
            let used = measured.consumed(WorkDomain::XPathNodeVisit);
            assert!(used > 0);
            for limit in [used - 1, used] {
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = limit;
                let result = execute(
                    &compiled,
                    &source,
                    "budget",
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
        }
        for excluded in [
            "j[@a='x'] &lt; j[@a='y']",
            "j = j",
            "j[@a='x'] = 'first'",
            "j[@a='x'][1] = j[@a='y']",
            "j[@a='x']/j = j[@a='y']",
            "p:j[@a='x'] = j[@a='y']",
            "j[@p:a='x'] = j[@a='y']",
            "j[@a='x'] = $v",
            "j[@a=1] = j[@a=2]",
        ] {
            let error = comparison(version, excluded).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{excluded}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn variable_number_comparisons_use_xml_whitespace() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/><xsl:template match="doc"><xsl:variable name="x" select="group/*"/>
    <xsl:value-of select="$x=34"/>|<xsl:value-of select="34!=$x"/>|<xsl:if test="$x &gt; 33">gt</xsl:if>
    </xsl:template></xsl:stylesheet>"#;
    let program = compiler_program(sheet, false);
    for (nodes, expected) in [
        ("<n>&#xA0;34&#xA0;</n>", "false|true|"),
        ("<n>&#x9;34&#xD;&#xA; </n>", "true|false|gt"),
        ("<n>34</n><n>bad</n>", "true|true|gt"),
        ("", "false|false|"),
    ] {
        let input = source_numbers::input(&format!("<doc><group>{nodes}</group></doc>"));
        source_arithmetic::measured_controls(
            &program,
            &input,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
}

fn local_comparison_sheet(path: &str, reads: &str) -> String {
    format!(
        r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
    <xsl:output method="text"/><xsl:template match="doc"><xsl:variable name="x" select="{path}"/>{reads}</xsl:template></xsl:stylesheet>"#
    )
}

#[test]
fn selected_local_children_boolean_comparisons() {
    let input =
        source_numbers::input("<doc><g><a><n>0</n><n/></a><empty/><b xmlns='urn:b'/></g></doc>");
    for (path, expected) in [
        ("g/a/*", "true|false|true|false"),
        ("g/empty", "true|false|true|false"),
        ("g/empty/*", "false|true|false|true"),
        ("g/b", "false|true|false|true"),
    ] {
        let sheet = local_comparison_sheet(
            path,
            r#"<xsl:value-of select="$x=true()"/>|<xsl:value-of select="true()!=$x"/>|<xsl:value-of select="not(false()=$x)"/>|<xsl:value-of select="not($x!=false())"/>"#,
        );
        assert_eq!(
            execute(
                &compiler_program(&sheet, false),
                &input,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        source_arithmetic::measured_controls(
            &compiler_program(&sheet, true),
            &input,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
    for path in ["g//a[1]", "g/*", "g/a/b", "g/a[1]", "p:g/a", "/g/a"] {
        let sheet = local_comparison_sheet(path, "");
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
    let sheet = local_comparison_sheet("g/a", r#"<xsl:value-of select="not(true()=$unknown)"/>"#);
    assert_eq!(
        selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
    let future = local_comparison_sheet("g/a", "").replace("1.0", "2.0");
    assert_eq!(
        selected(&[(PRINCIPAL, &future)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn variable_numeric_literal_preserves_typed_scalars() {
    let input = source_numbers::input("<doc/>");
    for (select, expected) in [
        ("contains('x','x')", "true|false|false|gt"),
        ("contains('x','y')", "false|true|true|"),
        ("'true'", "false|true|false|"),
        ("1", "false|true|false|gt"),
    ] {
        let sheet = local_comparison_sheet(
            select,
            r#"<xsl:value-of select="$x=34"/>|<xsl:value-of select="34!=$x"/>|<xsl:value-of select="0=$x"/>|<xsl:if test="$x &gt; 0">gt</xsl:if>"#,
        );
        source_arithmetic::measured_controls(
            &compiler_program(&sheet, false),
            &input,
            expected,
            &[WorkDomain::ResultNode],
        );
    }
}

#[test]
fn variable_numeric_peer_uses_xml_whitespace() {
    let input = source_numbers::input("<doc><g><n>&#xA0;34</n><s> 34&#x9;</s></g></doc>");
    for (select, expected) in [
        ("g/n", "false|true"),
        ("g/s", "true|false"),
        ("'&#xA0;34'", "false|true"),
        ("' 34'", "true|false"),
    ] {
        let sheet = local_comparison_sheet(
            select,
            r#"<xsl:variable name="n" select="34"/><xsl:value-of select="$x=$n"/>|<xsl:value-of select="$n!=$x"/>"#,
        );
        source_arithmetic::measured_controls(
            &compiler_program(&sheet, false),
            &input,
            expected,
            &[WorkDomain::ResultNode],
        );
    }
}

#[test]
fn selected_variable_integer_equality_is_existential_before_negation() {
    let reads = r#"<xsl:value-of select="$x=34"/>|<xsl:value-of select="34!=$x"/>|<xsl:value-of select="not(34=$x)"/>|<xsl:value-of select="not($x!=34)"/>"#;
    let input = source_numbers::input(
        "<doc><group><g><a>34</a><b>bad</b><c>&#xA0;34</c></g><c>&#xA0;34</c><a>34</a></group></doc>",
    );
    for (path, expected) in [
        ("group/a", "true|false|false|true"),
        ("group/c", "false|true|true|false"),
        ("group/g/*", "true|true|false|false"),
        ("g/missing", "false|false|true|true"),
        ("'34'", "true|false|false|true"),
        ("34", "true|false|false|true"),
    ] {
        let sheet = local_comparison_sheet(path, reads);
        assert_eq!(
            execute(
                &compiler_program(&sheet, false),
                &input,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        source_arithmetic::measured_controls(
            &compiler_program(&sheet, true),
            &input,
            expected,
            &[WorkDomain::ResultNode],
        );
    }
    for expression in [
        "$x=+34",
        "-34=$x",
        "$x=3.4",
        "$x=2147483648",
        "$missing=34",
        "$x='3=4'",
    ] {
        let sheet = local_comparison_sheet(
            "group/a",
            &format!(r#"<xsl:value-of select="{expression}"/>"#),
        );
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{expression}"
        );
    }
    let fragment =
        local_comparison_sheet("34", reads).replace("select=\"34\"/>", ">34</xsl:variable>");
    source_arithmetic::measured_controls(
        &compiler_program(&fragment, true),
        &input,
        "true|false|false|true",
        &[WorkDomain::ResultNode],
    );
}

#[test]
fn ordinary_variable_string_equality_preserves_scalar_precedence() {
    let input = source_numbers::input("<doc/>");
    for (value, literal, expected) in [
        ("contains('ab','a')", "false", "true|false|true|Y"),
        ("contains('ab','c')", "", "true|false|true|Y"),
        ("contains('ab','c')", "false", "false|true|false|"),
        ("2", "02", "true|false|true|Y"),
        ("2", "&#x9;2 ", "true|false|true|Y"),
        ("2", "&#xA0;2", "false|true|false|"),
        ("2", "two", "false|true|false|"),
        ("'2'", "02", "false|true|false|"),
    ] {
        let reads = format!(
            r#"<xsl:value-of select="$x='{literal}'"/>|<xsl:value-of select="$x!='{literal}'"/>|<xsl:value-of select="not($x!='{literal}')"/>|<xsl:if test="$x='{literal}'">Y</xsl:if>"#
        );
        let sheet = local_comparison_sheet(value, &reads);
        let compiled = compiler_program(&sheet, false);
        assert_eq!(
            execute(
                &compiled,
                &input,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected,
            "{value} vs {literal}"
        );
    }
}

#[test]
fn selected_local_descendants_use_only_the_named_child_branches() {
    let input = source_numbers::input(
        "<doc xmlns:p='urn:p'><a>7</a><p:g><a>7</a></p:g><g><p:a>3</p:a><a>1</a><x><a>2</a></x></g><g><a>4</a></g></doc>",
    );
    let reads = r#"<xsl:value-of select="$x"/>|<xsl:value-of select="$x=2"/>|<xsl:value-of select="$x=3"/>|<xsl:value-of select="$x=4"/>|<xsl:value-of select="$x=7"/>"#;
    for (path, expected) in [
        ("g//a", "1|true|false|true|false"),
        ("g//*", "3|true|true|true|false"),
        ("g//g", "|false|false|false|false"),
    ] {
        let sheet = local_comparison_sheet(path, reads);
        assert_eq!(
            execute(
                &compiler_program(&sheet, false),
                &input,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected,
            "{path}"
        );
        source_arithmetic::measured_controls(
            &compiler_program(&sheet, true),
            &input,
            expected,
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
    for path in ["//a", "g//a/b", "g//a//b", "g//p:a", "*//a", "g//text()"] {
        assert_eq!(
            selected(&[(PRINCIPAL, &local_comparison_sheet(path, ""))])
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
}

#[test]
fn selected_literal_equality_keeps_existential_and_scalar_rules() {
    let input = source_numbers::input("<doc><g><v>foo</v><v>other</v><n>034</n></g></doc>");
    for (select, literal, expected) in [
        ("g//v", "foo", "true|true|false|false"),
        ("g//absent", "foo", "false|false|true|true"),
        ("g//n", "34", "false|true|true|false"),
        ("contains('ab','a')", "false", "true|false|false|true"),
        ("contains('ab','c')", "", "true|false|false|true"),
        ("2", "02", "true|false|false|true"),
        ("'2'", "02", "false|true|true|false"),
    ] {
        let reads = format!(
            r#"<xsl:value-of select="$x='{literal}'"/>|<xsl:value-of select="'{literal}'!=$x"/>|<xsl:value-of select="not($x='{literal}')"/>|<xsl:value-of select="not($x!='{literal}')"/>"#
        );
        let sheet = local_comparison_sheet(select, &reads);
        assert_eq!(
            execute(
                &compiler_program(&sheet, false),
                &input,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected,
            "{select}"
        );
        let domains = if select.starts_with("g//") {
            &[WorkDomain::ResultNode, WorkDomain::XPathNodeVisit][..]
        } else {
            &[WorkDomain::ResultNode][..]
        };
        source_arithmetic::measured_controls(
            &compiler_program(&sheet, true),
            &input,
            expected,
            domains,
        );
    }
    for excluded in [
        "$missing='foo'",
        "$x='a!=b'",
        "$x='foo bar'",
        "not(not($x='foo'))",
    ] {
        let sheet =
            local_comparison_sheet("g//v", &format!(r#"<xsl:value-of select="{excluded}"/>"#));
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{excluded}"
        );
    }
}

#[test]
fn local_named_child_keeps_direct_unqualified_siblings_in_order() {
    let input = source_numbers::input(
        "<doc xmlns:p='urn:p'><p:item>3</p:item><item>1</item><g><item>3</item></g><item>2</item></doc>",
    );
    let reads = r#"<xsl:value-of select="$x"/>|<xsl:value-of select="$x=2"/>|<xsl:value-of select="$x=3"/>"#;
    for (name, expected) in [("item", "1|true|false"), ("missing", "|false|false")] {
        let sheet = local_comparison_sheet(name, reads);
        for profile in [false, true] {
            source_arithmetic::measured_controls(
                &compiler_program(&sheet, profile),
                &input,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
        }
    }
    for path in ["p:item", "*", "child::item", "item[1]", "/item"] {
        let sheet = local_comparison_sheet(path, reads);
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
}
