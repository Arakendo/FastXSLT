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
        "translate(.,'a','A')",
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
