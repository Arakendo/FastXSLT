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
        ("g/a/n", "true|false|true|false"),
        ("g/a/b", "false|true|false|true"),
        ("/doc/g", "true|false|true|false"),
        ("/g/a", "false|true|false|true"),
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
    for path in [
        "g//a[1]", "g/*", "g/a/b/c", "g/a/é", "g/a/b[1]", "g/a[1]", "p:g/a", "/g/a/b",
    ] {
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
fn selected_local_descendants_distinguish_root_and_named_child_branches() {
    let input = source_numbers::input(
        "<doc xmlns:p='urn:p'><a>7</a><p:g><a>7</a></p:g><g><p:a>3</p:a><a>1</a><x><a>2</a></x></g><g><a>4</a></g></doc>",
    );
    let reads = r#"<xsl:value-of select="$x"/>|<xsl:value-of select="$x=2"/>|<xsl:value-of select="$x=3"/>|<xsl:value-of select="$x=4"/>|<xsl:value-of select="$x=7"/>"#;
    for (path, expected) in [
        ("//a", "7|true|false|true|true"),
        ("//a/b", "|false|false|false|false"),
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
    for path in [
        "//a/b/c",
        "g//a/b",
        "g//a//b",
        "g//p:a",
        "*//a",
        "g//text()",
    ] {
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

#[test]
fn local_literal_addition_uses_the_shared_numeric_binding() {
    let input = source_numbers::input("<doc/>");
    let reads = r#"<xsl:value-of select="$x"/>|<xsl:value-of select="$x=34"/>"#;
    for (expression, expected) in [
        ("10+7", "17|false"),
        ("017+17", "34|true"),
        ("999999999999999+999999999999999", "1999999999999998|false"),
    ] {
        let xml = local_comparison_sheet(expression, reads);
        for program in [
            compiler_program(&xml, false),
            selected(&[(PRINCIPAL, &xml)]).unwrap(),
        ] {
            source_arithmetic::measured_controls(
                &program,
                &input,
                expected,
                &[
                    WorkDomain::XsltInstruction,
                    WorkDomain::ResultNode,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    for expression in [
        "1+0",
        "-1+2",
        "1 + 2",
        "1.5+2",
        "1+2+3",
        "a+2",
        "1000000000000000+1",
    ] {
        let xml = local_comparison_sheet(expression, reads);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{expression}"
        );
    }
    let forward = local_comparison_sheet("10+7", reads).replace("1.0", "2.0");
    assert_eq!(
        selected(&[(PRINCIPAL, &forward)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn copying_a_local_sum_requires_the_proven_lexical_slot() {
    let input = source_numbers::input("<doc><a>other</a></doc>");
    let copy = r#"<xsl:copy-of select="$x"/>"#;
    let sheet = local_comparison_sheet(
        "10+7",
        &format!(r#"<xsl:variable name="y" select="a"/>{copy}|{copy}"#),
    );
    for program in [
        compiler_program(&sheet, false),
        selected(&[(PRINCIPAL, &sheet)]).unwrap(),
    ] {
        source_arithmetic::measured_controls(
            &program,
            &input,
            "17|17",
            &[
                WorkDomain::XPathOperation,
                WorkDomain::ResultNode,
                WorkDomain::ResultTextByte,
            ],
        );
    }
    for rejected in [
        sheet.replace("$x", "$y"),
        sheet.replace("$x", "$missing"),
        sheet.replace("10+7", "'17'"),
        sheet.replace("10+7", "17"),
        sheet.replace(r#"select="10+7"/>"#, ">tree</xsl:variable>"),
        sheet.replace(
            "<xsl:template ",
            r#"<xsl:variable name="x" select="'global'"/><xsl:template "#,
        ),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn empty_local_binding_has_string_value_and_copies_no_text() {
    let input = source_numbers::input("<doc/>");
    let sheet = local_comparison_sheet(
        "unused",
        r#"[<xsl:value-of select="$x"/>|<xsl:copy-of select="$x"/>]"#,
    )
    .replace(r#" select="unused""#, "");
    for compiled in [
        compiler_program(&sheet, false),
        selected(&[(PRINCIPAL, &sheet)]).unwrap(),
    ] {
        source_arithmetic::measured_controls(
            &compiled,
            &input,
            "[|]",
            &[
                WorkDomain::XsltInstruction,
                WorkDomain::XPathOperation,
                WorkDomain::ResultTextByte,
            ],
        );
    }
    let declaration = r#"<xsl:variable name="x"/>"#;
    let duplicate = sheet.replace(declaration, &declaration.repeat(2));
    let error = selected(&[(PRINCIPAL, &duplicate)]).unwrap_err();
    assert_eq!(error.category, FailureCategory::Invalid);
    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    for rejected in [
        sheet.replace("1.0", "2.0"),
        sheet.replace(declaration, r#"<xsl:variable name="x" select="''"/>"#),
        sheet.replace(
            declaration,
            r#"<xsl:variable name="x"><xsl:text> </xsl:text></xsl:variable>"#,
        ),
        sheet.replace(declaration, r#"<xsl:variable name="x">text</xsl:variable>"#),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn empty_string_when_tests_compare_each_node_independently() {
    let input = source_numbers::input("<doc><mixed/><mixed>v</mixed><empty/><full>v</full></doc>");
    let reads = r#"<xsl:choose><xsl:when test="$x = ''">E</xsl:when><xsl:otherwise>-</xsl:otherwise></xsl:choose><xsl:choose><xsl:when test="$x!=&quot;&quot;">N</xsl:when><xsl:otherwise>-</xsl:otherwise></xsl:choose>"#;
    for (select, expected) in [
        ("mixed", "EN"),
        ("empty", "E-"),
        ("full", "-N"),
        ("missing", "--"),
        ("''", "E-"),
        ("'a'", "-N"),
        ("1", "-N"),
        ("contains('a','b')", "E-"),
    ] {
        let xml = local_comparison_sheet(select, reads);
        for program in [
            compiler_program(&xml, false),
            selected(&[(PRINCIPAL, &xml)]).unwrap(),
        ] {
            source_arithmetic::measured_controls(
                &program,
                &input,
                expected,
                &[
                    WorkDomain::XsltInstruction,
                    WorkDomain::ResultNode,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    for other in ["$x = 'a'", "'' = $x", "$unknown = ''"] {
        let rejected = local_comparison_sheet("mixed", &reads.replace("$x = ''", other));
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{other}"
        );
    }
}

#[test]
fn local_wildcard_parent_selects_only_direct_unqualified_children() {
    let input = source_numbers::input(
        "<doc xmlns:p='urn:p'><item>3</item><p:g><p:item>3</p:item><item>1</item></p:g><g><item>2</item><g><item>3</item></g></g></doc>",
    );
    let reads = r#"<xsl:value-of select="$x"/>|<xsl:value-of select="$x=2"/>|<xsl:value-of select="$x=3"/>"#;
    for (path, expected) in [("*/item", "1|true|false"), ("*/missing", "|false|false")] {
        let sheet = local_comparison_sheet(path, reads);
        for profile in [false, true] {
            source_arithmetic::measured_controls(
                &compiler_program(&sheet, profile),
                &input,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::ResultNode,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    for path in ["*/p:item", "*/item[1]", "*/item/*", "*/*", "*//item"] {
        let xml = local_comparison_sheet(path, reads);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
}

#[test]
fn descendant_text_iteration_keeps_the_proven_local_source_order() {
    let sheet = local_comparison_sheet(
        "*/p",
        r#"|<xsl:for-each select="$x//text()"><xsl:value-of select="."/>;</xsl:for-each>|"#,
    );
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        source_arithmetic::measured_controls(
            &program,
            &source_numbers::input(
                "<doc xmlns:n='urn:n'><n:g><p>A<b>B</b>C<!--skip-->D</p><n:p>skip</n:p></n:g><g><p>雪</p></g></doc>",
            ),
            "|A;B;C;D;雪;|",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultNode,
                WorkDomain::ResultTextByte,
            ],
        );
        source_arithmetic::measured_controls(
            &program,
            &source_numbers::input("<doc><g><p/></g></doc>"),
            "||",
            &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
        );
    }
    for xml in [
        sheet.replace("*/p", "g/p"),
        sheet.replace("*/p", "'string'"),
        sheet.replace("$x//text()", "$x//node()"),
        sheet.replace("$x//text()", "$x//text()[1]"),
        sheet.replace("$x//text()", "$y//text()"),
        sheet.replace("<xsl:value-of", "<xsl:sort/><xsl:value-of"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

fn child_node_argument_sheet(path: &str, read: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="doc"><xsl:apply-templates select="a">
        <xsl:with-param name="nodes" select="{path}"/>
    </xsl:apply-templates></xsl:template>
    <xsl:template match="a"><xsl:param name="nodes">fallback</xsl:param>[{read}]</xsl:template>
    </xsl:stylesheet>"#
    )
}

#[test]
fn child_node_arguments_use_caller_focus_and_override_defaults() {
    let input = source_numbers::input(
        "<doc xmlns:n='urn:n'><n:a>skip</n:a><a>A<b>B</b><!--C--></a><a>D</a></doc>",
    );
    let read = r#"<xsl:value-of select="$nodes"/>"#;
    for (path, expected) in [
        ("a/text()", "[A][A]"),
        ("a/b/text()", "[B][B]"),
        ("a/comment()", "[C][C]"),
        ("a/b/comment()", "[][]"),
    ] {
        let xml = child_node_argument_sheet(path, read);
        for profile in [false, true] {
            source_arithmetic::measured_controls(
                &compiler_program(&xml, profile),
                &input,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XsltInstruction,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    for path in [
        "b/text()",
        "a//text()",
        "a/b/c/text()",
        "a/text()[1]",
        "a/node()",
    ] {
        let xml = child_node_argument_sheet(path, read);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{path}"
        );
    }
    let forward = child_node_argument_sheet("a/text()", read).replace("1.0", "2.0");
    assert_eq!(
        selected(&[(PRINCIPAL, &forward)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn supplied_node_iteration_distinguishes_empty_selection_from_omission() {
    let input = source_numbers::input("<doc><a>A<b>B</b>C<!--one--></a><a>D<!--two--></a></doc>");
    let read = r#"<xsl:for-each select="$nodes"><xsl:value-of select="."/>;</xsl:for-each>"#;
    for (path, expected) in [
        ("a/text()", "[A;C;D;][A;C;D;]"),
        ("a/b/text()", "[B;][B;]"),
        ("a/comment()", "[one;two;][one;two;]"),
        ("a/b/comment()", "[][]"),
    ] {
        let xml = child_node_argument_sheet(path, read);
        for profile in [false, true] {
            let program = compiler_program(&xml, profile);
            let error = execute(
                &program,
                &source_numbers::input("<a/>"),
                "omitted",
                &mut InvocationControl::unbounded(),
            )
            .unwrap_err();
            assert!(error.contains("FXRT0002"), "{error}");
            source_arithmetic::measured_controls(
                &program,
                &input,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XsltInstruction,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    let xml = child_node_argument_sheet("a/text()", read);
    for rejected in [
        xml.replace("a/text()", "'other'"),
        xml.replace("a/text()", "a"),
        xml.replace(
            "</xsl:apply-templates>",
            r#"</xsl:apply-templates><xsl:apply-templates select="a"/>"#,
        ),
        xml.replace("<xsl:value-of", "<xsl:sort/><xsl:value-of"),
        xml.replace("name=\"nodes\">fallback", "name=\"other\">fallback"),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &rejected)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn source_parameter_check_observes_compilation_limits_and_cancel() {
    let xml = child_node_argument_sheet(
        "a/text()",
        r#"<xsl:for-each select="$nodes"><xsl:value-of select="."/></xsl:for-each>"#,
    );
    let compile = |control: &mut InvocationControl| {
        selected_controlled(&[(PRINCIPAL, &xml)], PRINCIPAL, control)
    };
    let mut measured = InvocationControl::unbounded();
    compile(&mut measured).unwrap();
    let used = measured.consumed(WorkDomain::XdmNode);
    let mut limits = WorkLimits::unbounded();
    limits.xdm_nodes = used - 1;
    let limited = compile(&mut InvocationControl::new(
        CancellationToken::new(),
        limits,
    ))
    .unwrap_err();
    assert_eq!(limited.code, "FXCT0002");
    let cancelled = compile(
        &mut InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmNode, used - 1),
    )
    .unwrap_err();
    assert_eq!(cancelled.code, "FXCT0001");
    let mut exact = WorkLimits::unbounded();
    exact.xdm_nodes = used;
    compile(&mut InvocationControl::new(CancellationToken::new(), exact)).unwrap();
}

#[test]
fn source_argument_text_uses_each_nodes_numeric_context() {
    let input = source_numbers::input("<doc><a>11<b/>-3<!--gap-->bad</a></doc>");
    let xml = child_node_argument_sheet(
        "a/text()",
        r#"<xsl:for-each select="$nodes"><xsl:value-of select=".+6"/>;</xsl:for-each>"#,
    );
    for profile in [false, true] {
        source_arithmetic::measured_controls(
            &compiler_program(&xml, profile),
            &input,
            "[17;3;NaN;]",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XPathOperation,
                WorkDomain::ResultTextByte,
            ],
        );
    }
}

#[test]
fn child_equality_arguments_pass_an_existential_boolean_from_caller_focus() {
    let read = r#"<xsl:value-of select="$nodes"/>"#;
    let sheet = child_node_argument_sheet("a=b", read);
    for profile in [false, true] {
        let program = compiler_program(&sheet, profile);
        for (source, expected) in [
            (
                "<doc><a>X</a><a>Y</a><b>Z</b><b>Y</b></doc>",
                "[true][true]",
            ),
            ("<doc><a>01</a><b>1</b></doc>", "[false]"),
            ("<doc><a/></doc>", "[false]"),
        ] {
            let input = source_numbers::input(source);
            let mut domains = vec![WorkDomain::XPathNodeVisit, WorkDomain::ResultTextByte];
            if source.contains("<b>") {
                domains.push(WorkDomain::XPathOperation);
            }
            source_arithmetic::measured_controls(&program, &input, expected, &domains);
        }
    }
    for path in ["a!=b", "a=b/c", "a=b[1]", "a=p:b", "a=b=c"] {
        let sheet = child_node_argument_sheet(path, read);
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

pub(super) fn named_attribute_sheet(path: &str, read: &str) -> String {
    format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
    <xsl:output method="text"/>
    <xsl:template match="doc"><xsl:call-template name="show">
        <xsl:with-param name="_values" select="{path}"/>
    </xsl:call-template></xsl:template>
    <xsl:template name="show"><xsl:param name="_values"/>[{read}]</xsl:template>
    </xsl:stylesheet>"#
    )
}

#[test]
fn named_arguments_select_rooted_attributes_in_document_order() {
    let read = r#"<xsl:value-of select="$_values"/>"#;
    let xml = named_attribute_sheet("/doc/item/@val", read).replace(
        r#"name="_values"/>"#,
        r#"name="_values">default</xsl:param>"#,
    );
    for profile in [false, true] {
        let program = compiler_program(&xml, profile);
        for (src, want) in [
            (
                "<doc><item val='first'/><item val='second'/></doc>",
                "[first]",
            ),
            ("<doc><item/></doc>", "[]"),
        ] {
            source_arithmetic::measured_controls(
                &program,
                &source_numbers::input(src),
                want,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::ResultTextByte,
                    WorkDomain::XsltInstruction,
                ],
            );
        }
    }
    for path in [
        "/doc/@val",
        "/doc/item/@*",
        "/doc/item/@p:v",
        "/doc/item[1]/@val",
        "/doc/item/@val/more",
        "/doc/item/@é",
    ] {
        let xml = named_attribute_sheet(path, read);
        assert_eq!(
            selected(&[(PRINCIPAL, &xml)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn named_attribute_iteration_requires_consistent_source_arguments() {
    let xml = named_attribute_sheet(
        "/doc/item/@val",
        r#"<xsl:for-each select="$_values"><xsl:value-of select="position()"/>:<xsl:value-of select="."/>;</xsl:for-each>"#,
    );
    for profile in [false, true] {
        let program = compiler_program(&xml, profile);
        for (src, want) in [
            (
                "<doc><item val='y'/><item/><item val='x'/></doc>",
                "[1:y;2:x;]",
            ),
            ("<doc><item/></doc>", "[]"),
        ] {
            source_arithmetic::measured_controls(
                &program,
                &source_numbers::input(src),
                want,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::ResultTextByte,
                    WorkDomain::XsltInstruction,
                ],
            );
        }
    }
    for extra in [
        r#"<xsl:call-template name="show"/>"#,
        r#"<xsl:call-template name="show"><xsl:with-param name="_values" select="'scalar'"/></xsl:call-template>"#,
        r#"<xsl:apply-templates select="item"/>"#,
    ] {
        let bad = xml.replace(
            "</xsl:call-template>",
            &format!("</xsl:call-template>{extra}"),
        );
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    for bad in [
        xml.replace("<xsl:value-of select=\"position()\"/>", "<xsl:sort/>"),
        xml.replace("with-param name=\"_values\"", "with-param name=\"_other\""),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn named_arguments_cross_one_wildcard_group_only() {
    let read = r#"<xsl:for-each select="$_values"><xsl:value-of select="position()"/>:<xsl:value-of select="."/>;</xsl:for-each>"#;
    let sheet = named_attribute_sheet("/doc/*/item/@val", read).replace("_values", "group.values");
    let input = source_numbers::input(
        r#"<doc xmlns:p="urn:p"><item val="shallow"/>text<!--gap--><p:group><item val="first"/><p:item val="wrong"/><item p:val="wrong"/></p:group><g><deep><item val="deep"/></deep><item val="last"/></g></doc>"#,
    );
    for profile in [false, true] {
        source_arithmetic::measured_controls(
            &compiler_program(&sheet, profile),
            &input,
            "[1:first;2:last;]",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::ResultTextByte,
                WorkDomain::XsltInstruction,
            ],
        );
    }
    for path in [
        "/*/group/item/@val",
        "/doc/group/*/@val",
        "/doc/*/*/item/@val",
        "/doc//item/@val",
        "/doc/*/item/@*",
        "/doc/*[1]/item/@val",
    ] {
        let bad = named_attribute_sheet(path, read);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
