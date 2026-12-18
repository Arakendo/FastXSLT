//! Selected literal string-function admission, shared semantics and controls.
use super::*;

#[test]
fn selected_b12_source_string_predicates() {
    values(&[
        ("contains(r/group/a,'n')", "true"),
        ("contains(r/group/a,'two')", "false"),
        ("contains(r/group/a,'N')", "false"),
        ("contains(r/missing,'')", "true"),
        ("contains(r/missing,'x')", "false"),
        ("contains(r,'a')", "false"),
        ("starts-with(r/group/a,'on')", "true"),
        ("starts-with(r/group/a,'tw')", "false"),
        ("starts-with(r/group/a,'On')", "false"),
        ("starts-with(r/missing,'')", "true"),
        ("starts-with(r/missing,'x')", "false"),
        ("starts-with(r,'x')", "false"),
    ]);
    let input = Document::from_parsed(
        parse_document(
            "urn:b12-predicate-source",
            "<r><a>雪<b>😀</b>x</a><a>second</a></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for expression in ["contains(r/a,'😀')", "starts-with(r/a,'雪😀')"] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "unicode-predicate",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "true"
            );
        }
    }
    excluded(&[
        "contains(..,'a')",
        "contains(r/@*,'a')",
        "contains(/r,'a')",
        "contains(r/*,'a')",
        "contains(r/a[1],'a')",
        "contains(r,$v)",
        "contains(r,../r)",
        "contains(r,1)",
        "contains(r,'a','b')",
        "contains(string(r),'a')",
        "fn:contains(r,'a')",
        "starts-with(r/@*,'a')",
        "starts-with(r,r)",
        "starts-with(r,'a') and true()",
    ]);
    for expression in ["contains(r/group/a,'n')", "starts-with(r/group/a,'on')"] {
        source_string_controls(expression, "true");
        let compiled = program("2.0", expression).unwrap();
        let mut limits = WorkLimits::unbounded();
        limits.xpath_operations = 0;
        assert!(
            execute(
                &compiled,
                &source(),
                "predicate-budget",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathOperation, 0);
        assert!(
            execute(&compiled, &source(), "predicate-cancel", &mut cancelled)
                .unwrap_err()
                .contains("FXCT0001")
        );
        assert_eq!(
            execute(
                &compiled,
                &source(),
                "predicate-reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "true"
        );
    }
}

#[test]
fn selected_b12_string_length_cardinality_preflight() {
    let mut actual = Vec::new();
    for version in ["1.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="string-length(r/group/a)"/></xsl:template></xsl:stylesheet>"#
        );
        let document = Document::from_parsed(
            parse_document(
                "urn:b12-length",
                xml.as_bytes(),
                super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        actual.push(execute(
            &compile_stylesheet(&document).unwrap(),
            &source(),
            "length-preflight",
            &mut InvocationControl::unbounded(),
        ));
    }
    assert!(actual[1].as_ref().unwrap_err().contains("XPTY0004"));
    assert_eq!(actual[0].as_ref().map(String::as_str), Ok("3"));
}

#[test]
fn selected_b12_string_length_repair_controls() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b12-length-source",
            "<r><a>雪<b>😀</b><!--ignored--><?pi ignored?>x</a><a>second</a></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    let compile = |expression: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
        );
        compile_stylesheet(
            &Document::from_parsed(
                parse_document(
                    "urn:b12-length-style",
                    xml.as_bytes(),
                    super::super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap(),
        )
        .unwrap()
    };
    for (expression, expected) in [
        ("string-length(r/a)", "3"),
        ("string-length(r/missing)", "0"),
        ("string-length(r/a/b)", "1"),
        ("string-length(string(r/a))", "3"),
    ] {
        assert_eq!(
            execute(
                &compile(expression),
                &input,
                "length-shapes",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
    let compiled = compile("string-length(r/a)");
    for domain in [
        WorkDomain::XPathNodeVisit,
        WorkDomain::XdmStringValueNode,
        WorkDomain::XPathOperation,
    ] {
        let mut limits = WorkLimits::unbounded();
        match domain {
            WorkDomain::XPathNodeVisit => limits.xpath_node_visits = 0,
            WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = 0,
            WorkDomain::XPathOperation => limits.xpath_operations = 0,
            _ => unreachable!(),
        }
        assert!(
            execute(
                &compiled,
                &input,
                "length-budget",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert!(
            execute(
                &compiled,
                &input,
                "length-cancel",
                &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
    }
    assert_eq!(
        execute(
            &compiled,
            &input,
            "length-reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "3"
    );
    // S9 admits the same named-child path under all selected declarations.
    for version in ["1.0", "2.0", "3.0"] {
        assert_eq!(
            execute(
                &program(version, "string-length(r/a)").unwrap(),
                &input,
                "selected-length",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "3"
        );
    }
}

#[test]
fn selected_b12_string_length_child_path() {
    values(&[
        ("string-length(r/group/a)", "3"),
        ("string-length(r)", "6"),
        ("string-length(r/missing)", "0"),
    ]);
    excluded(&[
        "string-length(.,.)",
        "string-length($v)",
        "string-length(@a)",
        "string-length(r/@a)",
        "string-length(/r/a)",
        "string-length(r/*)",
        "string-length(r/a[1])",
        "string-length($v)",
        "string-length(string(r))",
        "fn:string-length(r)",
    ]);
    source_string_controls("string-length(r/group/a)", "3");
}

fn source_string_controls(expression: &str, expected: &str) {
    let compiled = program("2.0", expression).unwrap();
    for strings in [false, true] {
        let mut limits = WorkLimits::unbounded();
        if strings {
            limits.xdm_string_value_nodes = 0;
        } else {
            limits.xpath_node_visits = 0;
        }
        assert!(
            execute(
                &compiled,
                &source(),
                "source-string-budget",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
    }
    let mut cancelled =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmStringValueNode, 0);
    assert!(
        execute(&compiled, &source(), "source-string-cancel", &mut cancelled)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            &compiled,
            &source(),
            "source-string-reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
    controls(expression);
}

#[test]
fn selected_b12_numeric_comparison_preflight() {
    for (version, expected) in [
        ("1.0", ["true", "true", "true", "true"]),
        ("3.0", ["true", "true", "false", "false"]),
    ] {
        let mut actual = Vec::new();
        for expression in [
            "1 = 1.00",
            "1.9999999 &lt; 2.0",
            "9007199254740993 = 9007199254740992",
            "1.00000000000000001 = 1",
        ] {
            let xml = format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
            );
            let document = Document::from_parsed(
                parse_document(
                    "urn:b12-comparison",
                    xml.as_bytes(),
                    super::super::super::super::XML_LIMITS,
                )
                .unwrap(),
            )
            .unwrap();
            actual.push(
                execute(
                    &compile_stylesheet(&document).unwrap(),
                    &source(),
                    "comparison-preflight",
                    &mut InvocationControl::unbounded(),
                )
                .unwrap(),
            );
        }
        assert_eq!(actual, expected, "{version}");
    }
    controls("1 = 1");
}

#[test]
fn selected_b12_finite_literal_comparisons() {
    values(&[
        ("1=1.0", "true"),
        ("2147483648=2147483648", "true"),
        ("1 = 1.00", "true"),
        ("1 != 1.00", "false"),
        ("1.9999999 &lt; 2.0", "true"),
        ("2.0000001 &lt; 2.0", "false"),
        ("9007199254740993 = 9007199254740992", "true"),
        ("1.00000000000000001 = 1", "true"),
        (".5 &lt;= 0.50", "true"),
        ("-.5 &gt; -1.", "true"),
        ("-0.0 &gt;= 0", "true"),
        ("0 &lt; -0", "false"),
        ("1.0000000000000002 != 1", "true"),
    ]);
    excluded(&[
        "1.5 = '1.5'",
        "1.5 = true()",
        "1.5 = r",
        "1.5 = $v",
        "1.5 + 1 = 2.5",
        "1e0 = 1",
        "+1 = 1",
        "NaN = 1",
        "INF = 1",
        "1.5 = 1.5 = 1.5",
        "(1.5 = 1.5) and true()",
    ]);
    controls("1.00000000000000001 = 1");
    let compiled = program("2.0", "1.5 = 1.50").unwrap();
    let mut limits = WorkLimits::unbounded();
    limits.xpath_operations = 0;
    assert!(
        execute(
            &compiled,
            &source(),
            "comparison-budget",
            &mut InvocationControl::new(CancellationToken::new(), limits)
        )
        .unwrap_err()
        .contains("FXCT0002")
    );
    let mut cancelled =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XPathOperation, 0);
    assert!(
        execute(&compiled, &source(), "comparison-cancel", &mut cancelled)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            &compiled,
            &source(),
            "comparison-reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "true"
    );
}

#[test]
fn selected_b12_substring_rounding_preflight() {
    let mut actual = Vec::new();
    for (version, expression) in [
        ("1.0", "substring('12345', 1.5, 2.6)"),
        ("1.0", "round(0.49999999999999994)"),
        ("1.0", "substring('12345', 0.49999999999999994, 1)"),
        ("3.0", "substring('12345', 0.49999999999999994, 1)"),
    ] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expression}"/></xsl:template></xsl:stylesheet>"#
        );
        let document = Document::from_parsed(
            parse_document(
                "urn:b12-substring",
                xml.as_bytes(),
                super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        actual.push(
            execute(
                &compile_stylesheet(&document).unwrap(),
                &source(),
                "substring-preflight",
                &mut InvocationControl::unbounded(),
            )
            .unwrap(),
        );
    }
    // XPath substring uses the rounded start and rounded length separately.
    // The finite double immediately below 0.5 rounds to zero, so with length
    // one the selected interval contains no 1-based character positions.
    assert_eq!(actual, ["234", "0", "", ""]);
}

fn values(cases: &[(&str, &str)]) {
    for version in ["1.0", "2.0", "3.0"] {
        for &(expression, expected) in cases {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "literal-string",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
    }
}

#[test]
fn selected_b12_substring_literals() {
    values(&[
        // B25-S22 admits bounded non-finite literal arguments.
        ("substring('abc',1 div 0)", ""),
        ("substring('abcdefghi',2,4)", "bcde"),
        ("substring('12345',1.5,2.6)", "234"),
        ("substring('12345',0.49999999999999994,1)", ""),
        ("substring('12345',1,0.49999999999999994)", ""),
        ("substring('12345',-1.5,3)", "1"),
        ("substring('12345',0,3)", "12"),
        ("substring('12345',2)", "2345"),
        ("substring('12345',-0)", "12345"),
        ("substring('12345',9,3)", ""),
        ("substring('12345',2,99)", "2345"),
        ("substring('12345',2,-1)", ""),
        ("substring('12345',2,0)", ""),
        ("substring('雪😀x',2,1)", "😀"),
        ("substring('',1)", ""),
        ("substring(&quot;a,b&quot;,.5,2.)", "a,"),
    ]);
    excluded(&[
        "substring(r/@*,1)",
        "substring(.,1)",
        "substring($v,1)",
        "substring('abc',1e0)",
        "substring('abc',+1)",
        "substring('abc',NaN)",
        "substring('abc',INF)",
        "substring('abc',1+1)",
        "substring('abc',number('1'))",
        "substring('abc',1,2,3)",
        "substring('abc')",
        "fn:substring('abc',1)",
    ]);
    controls("substring('雪😀x',2,1)");
}

fn excluded(cases: &[&str]) {
    for version in ["1.0", "2.0", "3.0"] {
        for &expression in cases {
            assert_eq!(
                program(version, expression).unwrap_err().category,
                FailureCategory::Unsupported,
                "{version}: {expression}"
            );
        }
    }
}

#[test]
fn selected_b12_contains_literals() {
    values(&[
        ("contains('abc','bc')", "true"),
        ("contains('abc','bd')", "false"),
        ("contains('ab','abc')", "false"),
        ("contains('abc','')", "true"),
        ("contains('','')", "true"),
        ("contains('','a')", "false"),
        ("contains('Abc','a')", "false"),
        ("contains('雪😀x','😀')", "true"),
        ("contains('é','e\u{301}')", "false"),
        ("contains('a,b()','b()')", "true"),
    ]);
    excluded(&[
        "contains(r/@*,'a')",
        "contains(..,'a')",
        "contains($a,'a')",
        "contains(1,'1')",
        "contains(true(),'tr')",
        "contains()",
        "contains('a')",
        "contains('a','a','uri')",
        "fn:contains('a','a')",
        "contains(string('a'),'a')",
        "contains('a','a') or true()",
    ]);
    controls("contains('雪😀x','😀')");
}

#[test]
fn selected_b12_delimiter_literals() {
    values(&[
        ("substring-before('a/b/c','/')", "a"),
        ("substring-after('a/b/c','/')", "b/c"),
        ("substring-before('abc','z')", ""),
        ("substring-after('abc','z')", ""),
        ("substring-before('abc','')", ""),
        ("substring-after('abc','')", "abc"),
        ("substring-before('','')", ""),
        ("substring-after('','x')", ""),
        ("substring-before('雪😀x','😀')", "雪"),
        ("substring-after('雪😀x','😀')", "x"),
        ("substring-before('a,b()','b()')", "a,"),
        ("substring-after('é','e\u{301}')", ""),
    ]);
    for name in ["substring-before", "substring-after"] {
        for args in [
            "r/@*,'a'",
            ".,'a'",
            "$a,'a'",
            "1,'1'",
            "",
            "'a'",
            "'a','a','uri'",
            "string('a'),'a'",
        ] {
            excluded(&[&format!("{name}({args})")]);
        }
        excluded(&[&format!("fn:{name}('a','a')")]);
    }
    excluded(&["substring(r/@*,1,2)"]);
    controls("substring-after('雪😀x','😀')");
}

#[test]
fn selected_b12_concat_literals() {
    values(&[
        ("concat('x','yz')", "xyz"),
        ("concat('','','')", ""),
        ("concat('雪','😀','é','x')", "雪😀éx"),
        ("concat('a,b','()')", "a,b()"),
        ("concat(&quot;a'b&quot;,'c')", "a'bc"),
    ]);
    excluded(&[
        "concat()",
        "concat('a')",
        "concat('a',1.5)",
        "concat(r,true())",
        "concat('a',r/@a)",
        "concat('a',.)",
        "concat('a',string(string('b')))",
        "concat('a',concat('b','c'))",
        "fn:concat('a','b')",
    ]);
    let oversized = format!("concat('{}','b')", "a".repeat(4096));
    for version in ["1.0", "2.0", "3.0"] {
        // The previously admitted literal/variable concat path diagnoses an
        // unbound variable; this slice must not replace that with Unsupported.
        assert_eq!(
            program(version, "concat('a',$v)").unwrap_err().category,
            FailureCategory::Invalid
        );
    }
    excluded(&[&oversized]);
    controls("concat('雪','😀')");
}

#[test]
fn long_literal_concat_bounds_syntax_and_utf8_payload_independently() {
    let payload = "雪,".repeat(1024);
    let literals = vec!["'雪,'"; 1024].join(",");
    let expression = format!("concat({literals})");
    let padding = " ".repeat(8192 - expression.len());
    let exact = format!("concat({padding}{literals})");
    assert_eq!(exact.len(), 8192);
    let compiled = program("1.0", &exact).unwrap();
    for bytes in [4095, 4096] {
        let mut limits = WorkLimits::unbounded();
        limits.result_text_bytes = bytes;
        let result = execute(
            &compiled,
            &source(),
            "bounded",
            &mut InvocationControl::new(CancellationToken::new(), limits),
        );
        if bytes == 4096 {
            assert_eq!(result.unwrap(), payload);
        } else {
            assert!(result.unwrap_err().contains("FXCT0002"));
        }
    }
    let mut cancelled =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::ResultTextByte, 0);
    assert!(
        execute(&compiled, &source(), "cancel", &mut cancelled)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            &compiled,
            &source(),
            "reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        payload
    );
    excluded(&[
        &format!("concat( {padding}{literals})"),
        &format!("concat({literals},'x')"),
        &format!("concat({literals},.)"),
        &format!("concat({literals},concat('',''))"),
    ]);
    for version in ["2.0", "3.0"] {
        assert_eq!(
            program(version, &exact).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_b12_string_length_literal() {
    values(&[
        ("string-length('This is a test')", "14"),
        ("string-length('')", "0"),
        ("string-length('雪😀')", "2"),
        ("string-length('e\u{301}')", "2"),
        ("string-length('é')", "1"),
        ("string-length('&#x9;&#xA;&#xD;')", "3"),
        ("string-length('a,b()')", "5"),
    ]);
    excluded(&[
        "string-length(.,.)",
        "string-length($v)",
        "string-length(r/@a)",
        "string-length($v)",
        "string-length(1)",
        "string-length(true())",
        "string-length('a','b')",
        "string-length(concat('a','b'))",
        "fn:string-length('a')",
        "string-length('a')=1",
    ]);
    controls("string-length('雪😀')");
}

#[test]
fn selected_b12_translate_literals() {
    values(&[
        ("translate('bar','abc','ABC')", "BAr"),
        ("translate('aba','aba','XYZ')", "XYX"),
        ("translate('aaab','ab','X')", "XXX"),
        ("translate('ab','ab','XYZ')", "XY"),
        ("translate('abc','','X')", "abc"),
        ("translate('','abc','ABC')", ""),
        ("translate('😀😀雪','😀','X')", "XX雪"),
        ("translate('a,b()','(),','XYZ')", "aZbXY"),
    ]);
    excluded(&[
        "translate()",
        "translate('a','a')",
        "translate('a','a','b','c')",
        "translate(r/@*,'a','b')",
        "translate(..,'a','b')",
        "translate($v,'a','b')",
        "translate(1,'1','b')",
        "translate('a',string('a'),'b')",
        "fn:translate('a','a','b')",
    ]);
    controls("translate('😀😀雪','😀','X')");
}

#[test]
fn selected_b12_normalize_space_literal_and_child_paths() {
    values(&[
        ("normalize-space('  a&#x9;&#xA;&#xD; b  ')", "a b"),
        ("normalize-space('')", ""),
        ("normalize-space('  ')", ""),
        ("normalize-space(' &#xA0; a &#xA0; ')", "\u{a0} a \u{a0}"),
        ("normalize-space('雪 😀')", "雪 😀"),
        ("normalize-space('a,b()')", "a,b()"),
    ]);
    let input = Document::from_parsed(
        parse_document(
            "urn:normalize-source",
            br"<r><a> first&#x9; value </a><a>second</a><empty/><nbsp>&#xA0; a &#xA0;</nbsp></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("normalize-space(r/a)", "first value"),
            ("normalize-space(r/missing)", ""),
            ("normalize-space(r/empty)", ""),
            ("normalize-space(r/nbsp)", "\u{a0} a \u{a0}"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "normalize-source",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    excluded(&[
        "normalize-space(.,.)",
        "normalize-space($v)",
        "normalize-space(@a)",
        "normalize-space(r/*)",
        "normalize-space(/r/a)",
        "normalize-space(r/a[1])",
        "normalize-space($v)",
        "normalize-space(1)",
        "normalize-space(true())",
        "normalize-space('a','b')",
        "normalize-space(string('a'))",
        "fn:normalize-space('a')",
    ]);
    let compiled = program("2.0", "normalize-space(r/a)").unwrap();
    for string_nodes in [false, true] {
        let mut limits = WorkLimits::unbounded();
        if string_nodes {
            limits.xdm_string_value_nodes = 0;
        } else {
            limits.xpath_node_visits = 0;
        }
        assert!(
            execute(
                &compiled,
                &input,
                "normalize-limited",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
    }
    let mut cancelled =
        InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmStringValueNode, 0);
    assert!(
        execute(&compiled, &input, "normalize-cancel", &mut cancelled)
            .unwrap_err()
            .contains("FXCT0001")
    );
    assert_eq!(
        execute(
            &compiled,
            &input,
            "normalize-recovery",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        "first value"
    );
    controls("normalize-space(r/group/a)");
}

#[test]
fn selected_local_literal_contains_is_a_boolean() {
    let sheet = |select: &str| {
        format!(
            r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:template match="doc">
        <xsl:variable name="x" select="{select}"/>
        <xsl:if test="$x">yes</xsl:if>|<xsl:value-of select="$x"/>|<xsl:value-of select="$x=34"/>
        </xsl:template></xsl:stylesheet>"#
        )
    };
    let input = source_numbers::input("<doc/>");
    let bounded = |size: usize| {
        format!(
            "contains('{}','a')",
            "a".repeat(size - "contains('','a')".len())
        )
    };
    for (select, expected) in [
        ("contains('foo','o')", "yes|true|true"),
        ("contains('foo','O')", "|false|false"),
        ("contains('雪,日', '雪,')", "yes|true|true"),
        ("contains('','')", "yes|true|true"),
        (&bounded(4096), "yes|true|true"),
    ] {
        let xml = sheet(select);
        assert_eq!(
            execute(
                &compiler_program(&xml, false),
                &input,
                "ordinary",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
        source_arithmetic::measured_controls(
            &compiler_program(&xml, true),
            &input,
            expected,
            &[WorkDomain::ResultNode, WorkDomain::XsltInstruction],
        );
    }
    for expr in [
        "contains(.,'a')",
        "contains('a')",
        "contains('a','a','b')",
        "contains('a',&#xA0;'a')",
        "starts-with('aa','a')",
        "contains('a' or 'b','a')",
        &bounded(4097),
    ] {
        assert_eq!(
            selected(&[(PRINCIPAL, &sheet(expr))]).unwrap_err().category,
            FailureCategory::Unsupported,
            "{expr}"
        );
    }
    let future = sheet("contains('foo','o')").replace("1.0", "2.0");
    assert_eq!(
        selected(&[(PRINCIPAL, &future)]).unwrap_err().category,
        FailureCategory::Unsupported
    );
}
