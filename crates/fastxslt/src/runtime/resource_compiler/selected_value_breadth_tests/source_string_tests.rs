//! Selected source-string admission and existing controlled first-node semantics.
use super::*;

#[path = "source_string_tests/position_tests.rs"]
mod positions;

#[path = "source_string_tests/language_tests.rs"]
mod languages;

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
        ("concat(r/group/a,1)", "one1"),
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
    excluded(&["@p:*", "@*:id", "r/@p:id", "./@p:id", "@p:id[1]", "p:r/a"]);
}

#[path = "source_string_tests/predicate_tests.rs"]
mod predicates;

#[test]
fn selected_b25_nonfinite_literal_substring() {
    let input = super::source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        let sheet = |expr: &str| {
            format!(
                r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:text>|</xsl:text><xsl:value-of select="{expr}"/><xsl:text>|</xsl:text></xsl:template></xsl:stylesheet>"#
            )
        };
        for (expr, expected) in [
            ("substring('12345',0 div 0,3)", "||"),
            ("substring('12345',1,0 div 0)", "||"),
            ("substring('12345',-42,1 div 0)", "|12345|"),
            ("substring('12345',-1 div 0,1 div 0)", "||"),
            ("substring('12345',1 div 0)", "||"),
            ("substring('12345',-1 div 0)", "|12345|"),
            ("substring('12345',1,1 div -0)", "||"),
            ("substring('12345',1,-1 div -0)", "|12345|"),
            ("substring('雪😀x',2,1 div 0)", "|😀x|"),
        ] {
            let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "nonfinite-substring",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                expected,
                "{expr}"
            );
            super::source_arithmetic::measured_controls(
                &compiled,
                &input,
                expected,
                &[WorkDomain::ResultNode],
            );
        }
        for expr in [
            "substring(r,1 div 0)",
            "substring($s,1 div 0)",
            "substring('abc',2 div 1)",
            "substring('abc',1+1)",
            "substring('abc',NaN)",
            "substring('abc',Infinity)",
            "substring('abc',+1 div 0)",
            "substring('abc',2147483648 div 0)",
            "substring('abc',1 div 0,2,3)",
            "substring('abc',number('1'))",
        ] {
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(expr))]).unwrap_err().category,
                FailureCategory::Unsupported,
                "{expr}"
            );
        }
    }
}

#[test]
fn selected_b25_explicit_attribute_axis() {
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expr}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
                )
            };
            for (expr, xml, expected) in [
                (
                    "attribute :: div",
                    "<r div='20'> <div>wrong</div></r>",
                    "20",
                ),
                ("attribute::div", "<r div='20'/>", "20"),
                ("attribute &#x9;::&#xA; div", "<r div='20'/>", "20"),
                ("attribute :: mod", "<r mod='7'/>", "7"),
                ("attribute :: div", "<r xmlns:p='urn:p' p:div='wrong'/>", ""),
                (
                    "attribute :: *",
                    "<r xmlns:p='urn:p' p:div='qualified'/>",
                    "qualified",
                ),
                ("attribute :: *", "<r/>", ""),
                ("attribute :: missing", "<r div='20'/>", ""),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                let input = super::source_numbers::input(xml);
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "attribute-axis",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                if !expected.is_empty() {
                    super::source_arithmetic::measured_controls(
                        &compiled,
                        &input,
                        expected,
                        &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
                    );
                }
            }
            for expr in [
                "attribute :: p:a",
                "attribute :: *[1]",
                "attribute :: div/a",
                "attribute : : div",
                "attribute :: node()",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(expr))]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
        }
    }
}

#[test]
fn selected_b25_source_integer_concat() {
    let input = super::source_numbers::input("<r> <a>雪😀</a><a>later</a></r>");
    for version in ["1.0", "2.0", "3.0"] {
        for strip in ["", r#"<xsl:strip-space elements="*"/>"#] {
            let sheet = |expr: &str| {
                format!(
                    r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}">{strip}<xsl:output method="text"/><xsl:template match="/"><xsl:value-of select="{expr}"/></xsl:template></xsl:stylesheet>"#
                )
            };
            for (expr, expected) in [
                ("concat(r/a,34)", "雪😀34"),
                ("concat(34,r/a)", "34雪😀"),
                ("concat(r/a,-34)", "雪😀-34"),
                ("concat(r/a,-0)", "雪😀0"),
                ("concat(r/missing,34)", "34"),
                (
                    "concat(r/a,'/',2147483647,-2147483648)",
                    "雪😀/2147483647-2147483648",
                ),
            ] {
                let compiled = selected(&[(PRINCIPAL, &sheet(expr))]).unwrap();
                assert_eq!(
                    execute(
                        &compiled,
                        &input,
                        "integer-concat",
                        &mut InvocationControl::unbounded()
                    )
                    .unwrap(),
                    expected
                );
                super::source_arithmetic::measured_controls(
                    &compiled,
                    &input,
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XPathOperation,
                        WorkDomain::ResultNode,
                    ],
                );
            }
            for expr in [
                "concat(r/a,true())",
                "concat(r/a,1.5)",
                "concat(r/a,+1)",
                "concat(r/a,1e1)",
                "concat(r/a,2147483648)",
                "concat(r/a,-2147483649)",
                "concat(r/@a,1)",
                "concat(r/a,string(1))",
                "concat(r/a,$n)",
            ] {
                assert_eq!(
                    selected(&[(PRINCIPAL, &sheet(expr))]).unwrap_err().category,
                    FailureCategory::Unsupported,
                    "{expr}"
                );
            }
            let at_limit = format!("concat(r/a,{})", vec!["1"; 63].join(","));
            let compiled = selected(&[(PRINCIPAL, &sheet(&at_limit))]).unwrap();
            assert_eq!(
                execute(
                    &compiled,
                    &input,
                    "limit",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                format!("雪😀{}", "1".repeat(63))
            );
            let over_limit = format!("concat(r/a,{})", vec!["1"; 64].join(","));
            assert_eq!(
                selected(&[(PRINCIPAL, &sheet(&over_limit))])
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported
            );
        }
    }
}

#[path = "source_string_tests/constant_position_tests.rs"]
mod constant_positions;

#[path = "source_string_tests/count_tests.rs"]
mod counts;

#[path = "source_string_tests/iteration_predicate_tests.rs"]
mod iteration_predicates;

#[path = "source_string_tests/literal_conversion_tests.rs"]
mod literal_conversions;

#[path = "source_string_tests/current_tests.rs"]
mod current_values;

#[path = "source_string_tests/context_conversion_tests.rs"]
mod context_conversions;

#[test]
fn translated_child_uses_bound_mapping_operands() {
    let compile = |expr: &str| {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
        <xsl:output method="text"/><xsl:template match="r">
        <xsl:variable name="x" select="'a雪'"/><xsl:variable name="y" select="'ab'"/>
        <xsl:value-of select="{expr}"/></xsl:template></xsl:stylesheet>"#
        );
        selected(&[(PRINCIPAL, &xml)])
    };
    let doc = Document::from_parsed(
        parse_document(
            "urn:map",
            "<r><a>ab雪z</a><a>ignore</a></r>".as_bytes(),
            super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (expr, expected) in [
        ("translate(a,concat($x,$y),'123')", "12z"),
        ("translate(a,'ab雪z',concat($x, $y))", "a雪ab"),
    ] {
        let program = compile(expr).unwrap();
        let run = |ctl: &mut InvocationControl| execute(&program, &doc, "mapping", ctl);
        let mut measured = InvocationControl::unbounded();
        assert_eq!(run(&mut measured).unwrap(), expected);
        let visits = measured.consumed(WorkDomain::XPathNodeVisit);
        assert!(visits > 0);
        assert!(
            run(&mut InvocationControl::unbounded()
                .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0))
            .unwrap_err()
            .contains("FXCT0001")
        );
        for n in [visits - 1, visits] {
            let mut limits = WorkLimits::unbounded();
            limits.xpath_node_visits = n;
            let result = run(&mut InvocationControl::new(
                CancellationToken::new(),
                limits,
            ));
            if n == visits {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(result.unwrap_err().contains("FXCT0002"));
            }
        }
    }
    for invalid in [
        "translate(a,concat($missing,$y),'X')",
        "translate(a,'X',concat($x,$missing))",
    ] {
        let err = compile(invalid).unwrap_err();
        assert_eq!(err.code, "XPST0008");
        assert_eq!(err.location.unwrap().resource, PRINCIPAL);
    }
    for excluded in [
        "translate(a/b,concat($x,$y),'X')",
        "translate(a,concat($x,$y),concat($y,$x))",
        "translate(a,'X',concat($x,$y,$x))",
        "translate(a,'X',concat($x,'y'))",
    ] {
        assert_eq!(
            compile(excluded).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}

#[test]
fn selected_literal_wrapped_parameter_concat() {
    let sheet = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
      <xsl:output method="text"/>
      <xsl:template match="/">
        <xsl:call-template name="emit"/>
        <xsl:call-template name="emit"><xsl:with-param name="v" select="42"/></xsl:call-template>
      </xsl:template>
      <xsl:template name="emit">
        <xsl:param name="v" select="'雪'"/>
        <xsl:value-of select="concat('x, ', $v, &quot;, )&quot;)"/>
      </xsl:template>
    </xsl:stylesheet>"#;
    for profile in [false, true] {
        super::source_arithmetic::measured_controls(
            &compiler_program(sheet, profile),
            &source(),
            "x, 雪, )x, 42, )",
            &[WorkDomain::XsltInstruction, WorkDomain::ResultTextByte],
        );
    }
    let error = selected(&[(PRINCIPAL, &sheet.replace("$v", "$missing"))]).unwrap_err();
    assert_eq!(error.code, "XPST0008");
    assert_eq!(error.location.unwrap().resource, PRINCIPAL);
    for excluded in [
        sheet.replace("1.0", "2.0"),
        sheet.replace("&quot;, )&quot;", "name()"),
        sheet.replace("$v,", "$v, $v,"),
        sheet.replace("x, ", &"x".repeat(4096)),
        sheet
            .replace(r#"<xsl:value-of select="concat("#, r#"<out a="{concat("#)
            .replace(r#"&quot;)"/>"#, r#"&quot;)}"/>"#),
    ] {
        let error = selected(&[(PRINCIPAL, &excluded)]).unwrap_err();
        assert_eq!(error.code, "FXAR0031");
    }
}

#[test]
fn context_substring_uses_each_key_hits_string_value_and_unicode_positions() {
    let source =
        source_numbers::input("<r><p>A<term>hit</term></p><p>雪😀X<term>hit</term></p></r>");
    let style = r#"<xsl:stylesheet version="1.0" xmlns:xsl="http://www.w3.org/1999/XSL/Transform">
        <xsl:output method="text"/><xsl:key name="k" match="p" use=".//term"/>
        <xsl:template match="/"><xsl:for-each select="key('k','hit')"><xsl:value-of select="substring(., 2, 2)"/></xsl:for-each></xsl:template>
    </xsl:stylesheet>"#;
    for compiled in [
        compile_stylesheet(&source_numbers::input(style)).unwrap(),
        selected(&[(PRINCIPAL, style)]).unwrap(),
    ] {
        source_arithmetic::measured_controls(
            &compiled,
            &source,
            "hi😀X",
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XdmStringValueNode,
                WorkDomain::XPathOperation,
                WorkDomain::ResultNode,
            ],
        );
    }
    for version in ["2.0", "3.0"] {
        assert_eq!(
            program(version, "substring(.,1,34)").unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
    excluded(&[
        "substring(.,2)",
        "substring(.,1.5,2)",
        "substring(.,1,@n)",
        "substring(.,-1,2)",
        "substring(.,1,1000000000000000)",
    ]);
}
