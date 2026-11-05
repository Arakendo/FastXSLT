//! B23-C01 shared repair controls; selected division remains guarded.
use super::*;

#[test]
fn b23_source_division_preflight() {
    let source = Document::from_parsed(parse_document("urn:b23:division", b"<r><a>7</a><a>99</a><b>2</b><three>3</three><neg>-2</neg><zero>0</zero><negzero>-0</negzero><large>9007199254740993</large><bad>word</bad><plus>+2</plus><nbsp>&#xA0;2&#xA0;</nbsp><xml> &#x9;2&#xA; </xml><div>8</div><mod>2</mod></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    let mut mismatches = Vec::new();
    for (expression, expected) in [
        ("a div b", "3.5"),
        ("div div mod", "4"),
        ("a div neg", "-3.5"),
        ("a div zero", "Infinity"),
        ("neg div zero", "-Infinity"),
        ("zero div zero", "NaN"),
        ("zero div neg", "0"),
        ("missing div b", "NaN"),
        ("bad div b", "NaN"),
        ("plus div b", "NaN"),
        ("nbsp div b", "NaN"),
        ("xml div b", "1"),
        ("a div three", "2.3333333333333335"),
        ("a div negzero", "-Infinity"),
        ("neg div negzero", "Infinity"),
        ("a div (zero div neg)", "-Infinity"),
        ("large div b", "4503599627370496"),
        ("(a div b) + b", "5.5"),
        ("(a div b) + (large + b)", "9007199254740998"),
        ("(large + b) + (a div b)", "9007199254740998"),
    ] {
        let xml = format!(
            r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
        );
        let style = Document::from_parsed(
            parse_document(
                PRINCIPAL,
                xml.as_bytes(),
                super::super::super::super::super::XML_LIMITS,
            )
            .unwrap(),
        )
        .unwrap();
        let compiled =
            crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap();
        let actual = execute(
            &compiled,
            &source,
            "division-preflight",
            &mut InvocationControl::unbounded(),
        );
        println!("{expression}: expected {expected}, actual {actual:?}");
        if actual.as_deref() == Ok(expected) {
            arithmetic_controls(&compiled, &source, expected);
        } else {
            mismatches.push(expression);
        }
    }
    assert!(
        mismatches.is_empty(),
        "B23-C01 unmet legacy division cases: {mismatches:?}"
    );
}

#[test]
fn selected_b23_child_division() {
    let source = Document::from_parsed(parse_document("urn:b23:division", b"<r><a>7</a><a>99</a><b>2</b><three>3</three><neg>-2</neg><zero>0</zero><negzero>-0</negzero><bad>word</bad><plus>+2</plus><nbsp>&#xA0;2&#xA0;</nbsp><xml> &#x9;2&#xA; </xml><div>8</div><mod>2</mod></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a div b", "3.5"),
            ("div div mod", "4"),
            ("a div three", "2.3333333333333335"),
            ("a div neg", "-3.5"),
            ("a div zero", "Infinity"),
            ("neg div zero", "-Infinity"),
            ("a div negzero", "-Infinity"),
            ("zero div zero", "NaN"),
            ("zero div neg", "0"),
            ("missing div b", "NaN"),
            ("bad div b", "NaN"),
            ("plus div b", "NaN"),
            ("nbsp div b", "NaN"),
            ("xml div b", "1"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, expression).unwrap(),
                &source,
                expected,
            );
        }
        for excluded in [
            "a mod 2",
            "a/@k div b",
            "a div 2",
            "-a div b",
            "(a div b)",
            "a div b mod a",
            "a div $b",
            "a div p:b",
        ] {
            let error = selected_child_program(version, excluded).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b23_attribute_division() {
    let source = Document::from_parsed(parse_document("urn:b23:attributes", b"<r xmlns:p='urn:p'><a/><a k='7'/><a k='99'/><b p:k='100' k='2'/><three k='3'/><neg k='-2'/><zero k='0'/><negzero k='-0'/><bad k='word'/><empty k=''/><div k='8'/><mod k='2'/><a xmlns='urn:n' k='999'/></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a/@k div b/@k", "3.5"),
            ("div/@k div mod/@k", "4"),
            ("a/@k div three/@k", "2.3333333333333335"),
            ("a/@k div neg/@k", "-3.5"),
            ("a/@k div zero/@k", "Infinity"),
            ("a/@k div negzero/@k", "-Infinity"),
            ("zero/@k div zero/@k", "NaN"),
            ("missing/@k div b/@k", "NaN"),
            ("a/@missing div b/@k", "NaN"),
            ("bad/@k div b/@k", "NaN"),
            ("empty/@k div b/@k", "NaN"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, expression).unwrap(),
                &source,
                expected,
            );
        }
        for excluded in [
            "a/@k mod b",
            "a/@k div b",
            "a div b/@k",
            "(a/@k) div b/@k",
            "a/@p:k div b/@k",
            "a/@* div b/@k",
            "a/@k div b/@k div a/@k",
        ] {
            let error = selected_child_program(version, excluded).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported);
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b24_child_division_chains() {
    let source=Document::from_parsed(parse_document("urn:b24-div-chain",b"<r><n>100</n><n>999</n><two>2</two><five>5</five><one>1</one><zero>0</zero><neg>-2</neg><negzero>-0</negzero><large>9007199254740993</large><bad>word</bad><div>8</div><mod>2</mod></r>",super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("n div two div five div two".to_owned(), "5"),
            ("div div mod div div".to_owned(), "0.5"),
            ("n div zero div neg".to_owned(), "-Infinity"),
            ("n div negzero div neg".to_owned(), "Infinity"),
            ("zero div zero div one".to_owned(), "NaN"),
            ("n div missing div one".to_owned(), "NaN"),
            ("n div bad div one".to_owned(), "NaN"),
            ("large div one div one".to_owned(), "9007199254740992"),
            ("n	div	five	div	two".to_owned(), "10"),
            (["two"; 16].join(" div "), "0.00006103515625"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, &expression).unwrap(),
                &source,
                expected,
            );
        }
        for expression in [
            "n div two div 2".to_owned(),
            "n div two * five".to_owned(),
            "(n div two) div five".to_owned(),
            "n div -two div five".to_owned(),
            "n/@x div two/@x div five/@x".to_owned(),
            "n div $v div five".to_owned(),
            ["two"; 17].join(" div "),
        ] {
            assert_eq!(
                selected_child_program(version, &expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}

#[test]
fn selected_b24_child_product_divisions() {
    let source=Document::from_parsed(parse_document("urn:b24-product-div",b"<r><n>100</n><n>999</n><two>2</two><five>5</five><one>1</one><zero>0</zero><negzero>-0</negzero><large>9007199254740993</large><bad>word</bad><div>8</div><mod>2</mod></r>",super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("(n*two*five)div five div two".to_owned(), "100"),
            ("(div*mod*one)div div".to_owned(), "2"),
            ("(large*one*one)div one".to_owned(), "9007199254740992"),
            ("(n*zero*one)div zero".to_owned(), "NaN"),
            ("(n*two*one)div negzero".to_owned(), "-Infinity"),
            ("(n*bad*one)div two".to_owned(), "NaN"),
            ("(n*missing*one)div two".to_owned(), "NaN"),
            (format!("({})div two", ["two"; 15].join("*")), "16384"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, &expression).unwrap(),
                &source,
                expected,
            );
        }
        for expression in [
            "(n*two)div five".to_owned(),
            "(n*two*five)div 2".to_owned(),
            "(n*two*five)mod two".to_owned(),
            "(n*two*five)div (two)".to_owned(),
            "((n*two*five))div two".to_owned(),
            "(n*two*five)div two + one".to_owned(),
            "(n*two*five)div -two".to_owned(),
            "(n*two*five)div $v".to_owned(),
            format!("({})div two", ["two"; 16].join("*")),
        ] {
            assert_eq!(
                selected_child_program(version, &expression)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{expression}"
            );
        }
    }
}
