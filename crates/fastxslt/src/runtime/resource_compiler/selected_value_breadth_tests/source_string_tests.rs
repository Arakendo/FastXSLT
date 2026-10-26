//! Selected source-string admission and existing controlled first-node semantics.
use super::*;

fn values(cases: &[(&str, &str)]) {
    for version in ["1.0", "2.0", "3.0"] {
        for &(expression, expected) in cases {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &source(),
                    "source-string",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{version}: {expression}"
            );
        }
    }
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

fn source_controls(expression: &str, expected: &str) {
    source_controls_in(
        expression,
        expected,
        &[
            WorkDomain::XPathNodeVisit,
            WorkDomain::XdmStringValueNode,
            WorkDomain::XPathOperation,
        ],
    );
}

fn source_controls_in(expression: &str, expected: &str, domains: &[WorkDomain]) {
    let compiled = program("2.0", expression).unwrap();
    for &domain in domains {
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
                &source(),
                "source-budget",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert!(
            execute(
                &compiled,
                &source(),
                "source-cancel",
                &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
            )
            .unwrap_err()
            .contains("FXCT0001")
        );
    }
    assert_eq!(
        execute(
            &compiled,
            &source(),
            "source-reuse",
            &mut InvocationControl::unbounded()
        )
        .unwrap(),
        expected
    );
    controls(expression);
}

#[test]
fn selected_b13_source_delimiters() {
    values(&[
        ("substring-before(r/group/a,'n')", "o"),
        ("substring-after(r/group/a,'n')", "e"),
        ("substring-before(r/group/a,'two')", ""),
        ("substring-after(r/group/a,'two')", ""),
        ("substring-before(r/group/a,'')", ""),
        ("substring-after(r/group/a,'')", "one"),
        ("substring-before(r/missing,'x')", ""),
        ("substring-after(r/missing,'')", ""),
    ]);
    let input = Document::from_parsed(
        parse_document(
            "urn:b13-source",
            "<r><a>雪😀/x/y</a><a>second</a></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("substring-before(r/a,'/')", "雪😀"),
            ("substring-after(r/a,'/')", "x/y"),
            ("substring-after(r/a,'😀')", "/x/y"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "unicode-delimiter",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    excluded(&[
        "substring-before(r/@*,'x')",
        "substring-after(r/@*,'x')",
        "substring-before(.,'x')",
        "substring-before(/r,'x')",
        "substring-before(r/*,'x')",
        "substring-before(r/a[1],'x')",
        "substring-before($v,'x')",
        "substring-before(r,r)",
        "substring-after(r,1)",
        "substring-after(string(r),'x')",
        "fn:substring-after(r,'x')",
        "substring-after(r,'x','y')",
    ]);
    source_controls("substring-before(r/group/a,'n')", "o");
    source_controls("substring-after(r/group/a,'n')", "e");
}

#[test]
fn selected_b13_source_translate() {
    values(&[
        ("translate(r/group/a,'one','ONE')", "ONE"),
        ("translate(r/group/a,'oo','XY')", "Xne"),
        ("translate(r/group/a,'ne','')", "o"),
        ("translate(r/group/a,'','XYZ')", "one"),
        ("translate(r/missing,'a','A')", ""),
    ]);
    let input = Document::from_parsed(
        parse_document(
            "urn:b13-translate",
            "<r><a>雪😀雪x</a><a>second</a></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("translate(r/a,'雪😀','AB')", "ABAx"),
            ("translate(r/a,'雪😀','A')", "AAx"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "unicode-translate",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    excluded(&[
        "translate(r/@*,'a','A')",
        "translate(..,'a','A')",
        "translate(/r,'a','A')",
        "translate(r/*,'a','A')",
        "translate(r/a[1],'a','A')",
        "translate($v,'a','A')",
        "translate(r,r,'A')",
        "translate(r,'a',r)",
        "translate(r,1,'A')",
        "translate(string(r),'a','A')",
        "fn:translate(r,'a','A')",
        "translate(r,'a')",
    ]);
    source_controls("translate(r/group/a,'one','ONE')", "ONE");
}

#[test]
fn selected_b13_source_substring() {
    values(&[
        ("substring(r/group/a,2)", "ne"),
        ("substring(r/group/a,1.5,1.6)", "ne"),
        ("substring(r/group/a,0,2)", "o"),
        ("substring(r/group/a,-1.5,3)", "o"),
        ("substring(r/group/a,-0)", "one"),
        ("substring(r/group/a,0.49999999999999994,1)", ""),
        ("substring(r/group/a,1,0.49999999999999994)", ""),
        ("substring(r/group/a,2,0)", ""),
        ("substring(r/group/a,2,-1)", ""),
        ("substring(r/group/a,9,3)", ""),
        ("substring(r/group/a,2,99)", "ne"),
        ("substring(r/missing,1)", ""),
    ]);
    let input = Document::from_parsed(
        parse_document(
            "urn:b13-substring",
            "<r><a>雪😀x</a><a>second</a></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        assert_eq!(
            execute(
                &program(version, "substring(r/a,2,1)").unwrap(),
                &input,
                "unicode-substring",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "😀"
        );
    }
    excluded(&[
        "substring(r/@*,1)",
        "substring(.,1)",
        "substring(/r,1)",
        "substring(r/*,1)",
        "substring(r/a[1],1)",
        "substring($v,1)",
        "substring(r,r)",
        "substring(r,1e0)",
        "substring(r,+1)",
        "substring(r,NaN)",
        "substring(r,1 div 0)",
        "substring(r,1+1)",
        "substring(r,number('1'))",
        "substring(string(r),1)",
        "substring(r,1,2,3)",
        "substring(r)",
        "fn:substring(r,1)",
    ]);
    source_controls("substring(r/group/a,2,1)", "n");
}

#[test]
fn selected_b13_source_string() {
    values(&[("string(r/group/a)", "one"), ("string(r/missing)", "")]);
    let input = Document::from_parsed(
        parse_document(
            "urn:b13-string",
            "<r><a>雪<b>😀</b><!--hidden--><?p hidden?>x</a><a>second</a></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        assert_eq!(
            execute(
                &program(version, "string(r/a)").unwrap(),
                &input,
                "string-text",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "雪😀x"
        );
    }
    excluded(&[
        "string()",
        "string(.)",
        "string(r/@a)",
        "string(/r)",
        "string(r/*)",
        "string(r/a[1])",
        "string($v)",
        "string(1.5)",
        "string(concat('x','y'))",
        "string(not(true()))",
        "string(string(r))",
        "string(r,r)",
        "fn:string(r)",
    ]);
    source_controls_in(
        "string(r/group/a)",
        "one",
        &[WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode],
    );
}

#[test]
fn selected_b13_attribute_string_operands() {
    let cases = [
        ("contains(r/group/a/@id,'irs')", "true"),
        ("starts-with(r/group/a/@id,'fir')", "true"),
        ("contains(r/group/a/@id,'second')", "false"),
        ("substring-before(r/group/a/@id,'s')", "fir"),
        ("substring-after(r/group/a/@id,'s')", "t"),
        ("translate(r/group/a/@id,'first','FIRST')", "FIRST"),
        ("substring(r/group/a/@id,2,2)", "ir"),
    ];
    values(&cases);
    for (expression, expected) in cases {
        source_controls(expression, expected);
    }
    values(&[
        ("starts-with(r/@missing,'')", "true"),
        ("substring-after(r/@missing,'')", ""),
        ("translate(r/@missing,'a','A')", ""),
        ("substring(r/@missing,1)", ""),
    ]);
    let input = Document::from_parsed(
        parse_document(
            "urn:b13-attribute",
            "<r><a id='雪😀x'/><a id='second'/><empty id=''/></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("substring(r/a/@id,2,1)", "😀"),
            ("translate(r/a/@id,'雪😀','AB')", "ABx"),
            ("substring-after(r/a/@id,'雪')", "😀x"),
            ("contains(r/empty/@id,'')", "true"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "attribute-string",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    for path in [
        "@id",
        "/r/@id",
        "./r/@id",
        "r/*/@id",
        "r/a[1]/@id",
        "r/@p:id",
        "r/@id/a",
        "r/@*",
        "r/@id/@id",
    ] {
        for expression in [
            format!("contains({path},'x')"),
            format!("starts-with({path},'x')"),
            format!("substring-before({path},'x')"),
            format!("substring-after({path},'x')"),
            format!("translate({path},'x','y')"),
            format!("substring({path},1)"),
        ] {
            excluded(&[&expression]);
        }
    }
}

#[test]
fn selected_b13_source_concatenation() {
    values(&[
        ("concat(r/group/a,r/group/a)", "oneone"),
        ("concat('雪😀',r/group/a,'/',r/missing,'!')", "雪😀one/!"),
        ("concat(r/missing,r/missing)", ""),
        ("concat(r/group/a,'first')", "onefirst"),
    ]);
    let at_limit = format!("concat({})", vec!["r/group/a"; 64].join(","));
    let expected = "one".repeat(64);
    values(&[(&at_limit, &expected)]);
    excluded(&[
        &format!("concat({})", vec!["r/group/a"; 65].join(",")),
        "concat(r/@a,'x')",
        "concat(/r,'x')",
        "concat(.,'x')",
        "concat(r/*,'x')",
        "concat(r/a[1],'x')",
        "concat(r,1)",
        "concat(r,true())",
        "concat(r,string(1))",
        "concat(r,concat('a','b'))",
    ]);
    source_controls("concat(r/group/a,'/',r/group/a)", "one/one");
}

#[test]
fn selected_b15_context_translate() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b15-context",
            "<r>a<b>雪😀a</b><!--hidden--><?p hidden?><empty/></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("translate(.,'a雪😀','ABC')", "ABCA"),
            ("translate(.,'aa雪😀','XY')", "XX"),
            ("translate(.,'','ABC')", "a雪😀a"),
            ("translate(.,'a雪😀','')", ""),
        ] {
            let compiled = program(version, expression).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "context",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/b"><xsl:value-of select="translate(.,'a','A')"/></xsl:for-each><xsl:for-each select="r/empty"><xsl:value-of select="translate(.,'a','A')"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input,
                "focus",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "雪😀A"
        );
    }
    excluded(&[
        "translate(..,'a','A')",
        "translate(.,r,'A')",
        "translate(.,'a',r)",
        "translate(string(.),'a','A')",
    ]);
    source_controls_in(
        "translate(.,'','')",
        "onetwo",
        &[WorkDomain::XdmStringValueNode, WorkDomain::XPathOperation],
    );
}

#[test]
fn selected_b15_context_contains() {
    values(&[
        ("contains(.,'onetwo')", "true"),
        ("contains(.,'twoone')", "false"),
        ("contains(.,'')", "true"),
    ]);
    let input = Document::from_parsed(
        parse_document(
            "urn:b15-contains",
            "<r>雪<b>😀</b><!--hidden--><?p hidden?><empty/></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("contains(.,'雪😀')", "true"),
            ("contains(.,'hidden')", "false"),
            ("contains(.,'😀雪')", "false"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "unicode",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/b"><xsl:value-of select="contains(.,'雪')"/></xsl:for-each><xsl:for-each select="r/empty"><xsl:value-of select="contains(.,'')"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input,
                "focus",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "falsetrue"
        );
    }
    excluded(&[
        "contains(..,'x')",
        "contains(.,r)",
        "contains(string(.),'x')",
        "starts-with(.,'x')",
    ]);
    source_controls_in(
        "contains(.,'two')",
        "true",
        &[WorkDomain::XdmStringValueNode, WorkDomain::XPathOperation],
    );
}

#[test]
fn selected_b15_contains_path_pair() {
    values(&[
        ("contains(r/group/a,r/group/a)", "true"),
        ("contains(r/group/a,r/missing)", "true"),
        ("contains(r/missing,r/group/a)", "false"),
        ("contains(r/missing,r/missing)", "true"),
    ]);
    let input = Document::from_parsed(parse_document("urn:b15-pair", "<r><main>雪<b>😀</b>alpha</main><main>needle</main><sub>needle</sub><sub>雪</sub><yes>😀</yes></r>".as_bytes(), super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("contains(r/main,r/sub)", "false"),
            ("contains(r/main,r/yes)", "true"),
            ("contains(r/yes,r/main)", "false"),
        ] {
            assert_eq!(
                execute(
                    &program(version, expression).unwrap(),
                    &input,
                    "pair",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="contains(main,yes)"/><xsl:value-of select="contains(main,sub)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input,
                "focus",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "truefalse"
        );
    }
    excluded(&[
        "contains(.,r)",
        "contains(r/@a,r)",
        "contains(r,r/@a)",
        "contains(/r,r)",
        "contains(r,r[1])",
        "starts-with(r,r)",
    ]);
    source_controls("contains(r/group/a,r/group/a)", "true");
}

#[test]
fn selected_b15_count_child_elements() {
    values(&[("count(*)", "1")]);
    let input = Document::from_parsed(
        parse_document(
            "urn:b15-count",
            b"<r a='x'>text<a/><p:a xmlns:p='urn:p'/><!--comment--><?p data?><empty/></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="count(*)"/><xsl:for-each select="r"><xsl:value-of select="count(*)"/></xsl:for-each><xsl:for-each select="r/empty"><xsl:value-of select="count(*)"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input,
                "counts",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "130"
        );
    }
    excluded(&[
        "count(@*)",
        "count(r/*)",
        "count(*)+1",
        "count(*[1])",
        "count(node())",
    ]);
    source_controls_in("count(*)", "1", &[WorkDomain::XPathNodeVisit]);
}

#[test]
fn selected_b15_focus_equality_value() {
    values(&[
        ("position()=1", "true"),
        ("1=position()", "true"),
        ("last()=0", "false"),
        ("4294967295=last()", "false"),
        ("position()=last()", "true"),
    ]);
    for version in ["1.0", "2.0", "3.0"] {
        let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/group/a"><xsl:value-of select="position()=2"/><xsl:value-of select="2=last()"/><xsl:value-of select="last()=position()"/><xsl:text>|</xsl:text></xsl:for-each><xsl:value-of select="position()=1"/></xsl:template></xsl:stylesheet>"#))]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &source(),
                "focus",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "falsetruefalse|truetruetrue|true"
        );
    }
    excluded(&[
        "position()!=2",
        "position()=2.0",
        "position()=-1",
        "position()=4294967296",
        "position()=ceiling(last() div 2)",
        "position()=1 or true()",
    ]);
    controls("position()=1");
}

#[test]
fn selected_b15_named_child_position() {
    let input = Document::from_parsed(parse_document("urn:b15-position", b"<r><a>one</a><b>other</b><p:a xmlns:p='urn:p'>wrong</p:a><a>t<b>w</b>o</a><a>three</a></r>", super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a[1]", "one"),
            ("a[2]", "two"),
            ("a[position()=3]", "three"),
            ("a[0]", ""),
            ("a[4294967295]", ""),
        ] {
            let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "positions",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    excluded(&[
        "a[-1]",
        "a[1.0]",
        "a[4294967296]",
        "a[1+1]",
        "a[1][1]",
        "a[last()]",
        "a[1=position()]",
        "r/a[1]",
        "node()[1]",
        "@*[1]",
    ]);
    source_controls_in(
        "r[1]",
        "onetwo",
        &[WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode],
    );
}

#[test]
fn selected_b15_text_position() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b15-text",
            b"<r>first<!--c-->second<?p x?>third<a/>fourth</r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("text()[1]", "first"),
            ("text()[position()=3]", "third"),
            ("text()[4]", "fourth"),
            ("text()[0]", ""),
            ("text()[5]", ""),
        ] {
            let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "texts",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
            if expression == "text()[1]" {
                assert!(
                    execute(
                        &compiled,
                        &input,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
                let mut limits = WorkLimits::unbounded();
                limits.xpath_node_visits = 0;
                assert!(
                    execute(
                        &compiled,
                        &input,
                        "budget",
                        &mut InvocationControl::new(CancellationToken::new(), limits)
                    )
                    .unwrap_err()
                    .contains("FXCT0002")
                );
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "reuse",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
            }
        }
    }
    excluded(&[
        "node()[1]",
        "comment()[1]",
        "text()[1][1]",
        "r/text()[1]",
        "text()[last()]",
    ]);
    let whitespace = Document::from_parsed(
        parse_document(
            "urn:b15-white",
            b"<r>  <a/>kept<b/>tail</r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (strip, expected) in [("", "  "), (r#"<xsl:strip-space elements="*"/>"#, "kept")] {
        let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="text()[1]"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &whitespace,
                "view",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            expected
        );
    }
}

#[test]
fn selected_b15_wildcard_position() {
    let input = Document::from_parsed(parse_document("urn:b15-wildcard", b"<r attr='wrong'>text<a>one</a><!--c--><p:b xmlns:p='urn:p'>two</p:b><?p x?><c>th<b>ree</b></c></r>", super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("*[1]", "one"),
            ("*[2]", "two"),
            ("*[position()=3]", "three"),
            ("*[0]", ""),
            ("*[4]", ""),
        ] {
            let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "wildcard",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
    }
    excluded(&[
        "@*[1]",
        "p:*[1]",
        "*[last()]",
        "*[@a][1]",
        "*[1]/a",
        "r/*[1]",
    ]);
    source_controls_in(
        "*[1]",
        "onetwo",
        &[WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode],
    );
}

#[test]
fn selected_b15_language_value() {
    let input = Document::from_parsed(
        parse_document(
            "urn:b15-lang",
            b"<r xml:lang='EN-us'><a/><b xml:lang='fr'/><c xml:lang=''/><d lang='fr'/></r>",
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("lang('en')", "truefalsefalsetrue"),
            ("lang('en-US')", "truefalsefalsetrue"),
            ("lang('e')", "falsefalsefalsefalse"),
            ("lang('fr')", "falsetruefalsefalse"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &format!(r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r/*"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "lang",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected
            );
        }
        assert_eq!(
            execute(
                &program(version, "lang('en')").unwrap(),
                &input,
                "document",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "false"
        );
    }
    excluded(&[
        "fn:lang('en')",
        "lang(@a)",
        "lang('en',.)",
        "lang('en') or true()",
        "lang()",
    ]);
    source_controls_in("lang('en')", "false", &[WorkDomain::XPathNodeVisit]);
}

#[test]
fn selected_b15_qualified_attribute() {
    let input = Document::from_parsed(parse_document("urn:b15-qname", "<r xmlns:q='urn:a' xmlns:z='urn:b' q:id='雪😀' z:id='other' id='plain' xml:lang='en'/>".as_bytes(), super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" xmlns:p="urn:a" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="@p:id"/><xsl:text>|</xsl:text><xsl:value-of xmlns:p="urn:b" select="@p:id"/><xsl:text>|</xsl:text><xsl:value-of select="@xml:lang"/><xsl:value-of select="@p:missing"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let compiled = selected(&[(PRINCIPAL, &xml)]).unwrap();
        assert_eq!(
            execute(
                &compiled,
                &input,
                "qualified",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "雪😀|other|en"
        );
        for domain in [WorkDomain::XPathNodeVisit, WorkDomain::XdmStringValueNode] {
            assert!(
                execute(
                    &compiled,
                    &input,
                    "cancel",
                    &mut InvocationControl::unbounded().cancelling_on_charge(domain, 0)
                )
                .unwrap_err()
                .contains("FXCT0001")
            );
        }
        let mut limits = WorkLimits::unbounded();
        limits.xpath_node_visits = 0;
        assert!(
            execute(
                &compiled,
                &input,
                "budget",
                &mut InvocationControl::new(CancellationToken::new(), limits)
            )
            .unwrap_err()
            .contains("FXCT0002")
        );
        assert_eq!(
            execute(
                &compiled,
                &input,
                "reuse",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "雪😀|other|en"
        );
        let failure = program(version, "@unbound:id").unwrap_err();
        assert_eq!(failure.category, FailureCategory::Invalid);
        assert!(format!("{failure:?}").contains("XPST0081"));
    }
    excluded(&["@p:*", "@*:id", "r/@p:id", "./@p:id", "@p:id[1]", "p:r"]);
}
