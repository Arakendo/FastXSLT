//! B24-C01 ordinary shared modulo regression; no selected admission.
use super::*;

#[test]
fn b24_source_modulo_preflight() {
    let source = Document::from_parsed(parse_document("urn:b24:modulo", b"<r><a>7</a><a>99</a><b>2</b><neg>-7</neg><negb>-2</negb><fraction>5.5</fraction><zero>0</zero><large>9007199254740993</large><bad>word</bad><attribute v='5.5'/><attribute v='99'/><divisor v='2'/><div>8</div><mod>2</mod></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    let mut mismatches = Vec::new();
    for (expression, expected) in [
        ("a mod b", "1"),
        ("neg mod b", "-1"),
        ("a mod negb", "1"),
        ("neg mod negb", "-1"),
        ("div mod mod", "0"),
        ("fraction mod b", "1.5"),
        ("a mod zero", "NaN"),
        ("zero mod zero", "NaN"),
        ("large mod b", "0"),
        ("missing mod b", "NaN"),
        ("bad mod b", "NaN"),
        ("9007199254740993 mod 2", "0"),
        ("attribute/@v mod divisor/@v", "1.5"),
        ("(large mod b) + (large + b)", "9007199254740994"),
        ("(large + b) + (large mod b)", "9007199254740994"),
        ("a div (negb mod b)", "-Infinity"),
    ] {
        let compiled = ordinary_modulo_program("1.0", expression);
        let actual = execute(
            &compiled,
            &source,
            "modulo-preflight",
            &mut InvocationControl::unbounded(),
        );
        println!("{expression}: expected {expected}, actual {actual:?}");
        if actual.as_deref() != Ok(expected) {
            mismatches.push(expression);
        } else if expression != "9007199254740993 mod 2" {
            arithmetic_controls(&compiled, &source, expected);
        }
    }
    assert!(
        mismatches.is_empty(),
        "Unmet legacy source-modulo cases: {mismatches:?}"
    );
}

fn ordinary_modulo_program(version: &str, expression: &str) -> StylesheetProgram {
    let xml = format!(
        r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="{version}"><xsl:output method="text"/><xsl:template match="/"><xsl:for-each select="r"><xsl:value-of select="{expression}"/></xsl:for-each></xsl:template></xsl:stylesheet>"#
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
    crate::compile::golden_stylesheet_experiment::compile_stylesheet(&style).unwrap()
}

#[test]
fn modulo_entry_keeps_modern_exact_rounding() {
    let source = Document::from_parsed(
        parse_document(
            "urn:b24:modern",
            b"<r><large>9007199254740993</large><b>2</b></r>",
            super::super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for (version, expected) in [("1.0", "0"), ("3.0", "1")] {
        arithmetic_controls(
            &ordinary_modulo_program(version, "large mod b"),
            &source,
            expected,
        );
    }
}

#[test]
fn selected_b24_child_modulo() {
    let source = Document::from_parsed(parse_document("urn:b24:selected-mod", b"<r><a>7</a><a>99</a><b>2</b><neg>-7</neg><negb>-2</negb><fraction>5.5</fraction><zero>0</zero><large>9007199254740993</large><bad>word</bad><div>8</div><mod>2</mod></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a mod b", "1"),
            ("neg mod b", "-1"),
            ("a mod negb", "1"),
            ("fraction mod b", "1.5"),
            ("a mod zero", "NaN"),
            ("zero mod zero", "NaN"),
            ("large mod b", "0"),
            ("missing mod b", "NaN"),
            ("bad mod b", "NaN"),
            ("div mod mod", "0"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, expression).unwrap(),
                &source,
                expected,
            );
        }
        for excluded in [
            "a/@v mod b",
            "a mod 2",
            "a mod $b",
            "p:a mod b",
            "a mod b mod a",
            "(a mod b)",
            "-a mod b",
        ] {
            let error = selected_child_program(version, excluded).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{excluded}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn selected_b24_attribute_modulo() {
    let source = Document::from_parsed(parse_document("urn:b24:attribute-mod", b"<r xmlns:p='urn:p'><a/><a v='7'/><a v='99'/><b p:v='100' v='2'/><neg v='-7'/><fraction v='5.5'/><zero v='0'/><large v='9007199254740993'/><bad v='word'/><empty v=''/><div v='8'/><mod v='2'/><a xmlns='urn:n' v='999'/></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a/@v mod b/@v", "1"),
            ("neg/@v mod b/@v", "-1"),
            ("fraction/@v mod b/@v", "1.5"),
            ("a/@v mod zero/@v", "NaN"),
            ("zero/@v mod zero/@v", "NaN"),
            ("large/@v mod b/@v", "0"),
            ("missing/@v mod b/@v", "NaN"),
            ("a/@missing mod b/@v", "NaN"),
            ("bad/@v mod b/@v", "NaN"),
            ("empty/@v mod b/@v", "NaN"),
            ("div/@v mod mod/@v", "0"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, expression).unwrap(),
                &source,
                expected,
            );
        }
        for excluded in [
            "a/@v mod b",
            "a/@v mod 2",
            "a/@p:v mod b/@v",
            "p:a/@v mod b/@v",
            "a/@* mod b/@v",
            "a/@v mod b/@v mod a/@v",
            "(a/@v mod b/@v)",
        ] {
            let error = selected_child_program(version, excluded).unwrap_err();
            assert_eq!(error.category, FailureCategory::Unsupported, "{excluded}");
            assert_eq!(error.location.unwrap().resource, PRINCIPAL);
        }
    }
}

#[test]
fn b24_source_arithmetic_precision_preflight() {
    let source = Document::from_parsed(parse_document("urn:b24:precision", b"<r><large>9007199254740993</large><one>1</one><two>2</two><three>3</three><tenth>0.1</tenth><fifth>0.2</fifth></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    let mut mismatches = Vec::new();
    for (expression, constant, expected) in [
        ("large + one", "9007199254740993 + 1", "9007199254740992"),
        ("large - one", "9007199254740993 - 1", "9007199254740991"),
        ("large * one", "9007199254740993 * 1", "9007199254740992"),
        ("tenth + fifth", "0.1 + 0.2", "0.30000000000000004"),
        ("two + three", "2 + 3", "5"),
    ] {
        let reference = execute(
            &ordinary_modulo_program("1.0", constant),
            &source,
            "constant-control",
            &mut InvocationControl::unbounded(),
        );
        assert_eq!(reference.as_deref(), Ok(expected), "constant {constant}");
        for (entry, compiled) in [
            ("ordinary", ordinary_modulo_program("1.0", expression)),
            (
                "selected",
                selected_child_program("1.0", expression).unwrap(),
            ),
        ] {
            let actual = execute(
                &compiled,
                &source,
                "source-precision",
                &mut InvocationControl::unbounded(),
            );
            println!(
                "{entry}: {expression}; constant {constant}: {reference:?}; source {actual:?}"
            );
            if actual.as_deref() == Ok(expected) {
                arithmetic_controls(&compiled, &source, expected);
            } else {
                mismatches.push(format!("{entry}:{expression}"));
            }
        }
    }
    assert!(
        mismatches.is_empty(),
        "Unmet legacy source precision: {mismatches:?}"
    );
}

#[test]
fn b24_legacy_arithmetic_attributes_and_extremes() {
    let xml = format!(
        "<r><large/><large v='9007199254740993'>9007199254740993</large><one v='1'>1</one><two>2</two><bad>word</bad><empty/><huge>{}</huge><tiny>-0.{}1</tiny></r>",
        "9".repeat(400),
        "0".repeat(400)
    );
    let source = Document::from_parsed(
        parse_document(
            "urn:b24:extreme",
            xml.as_bytes(),
            super::super::super::super::super::XML_LIMITS,
        )
        .unwrap(),
    )
    .unwrap();
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("large/@v+one/@v", "9007199254740992"),
            ("(large/@v)*(one/@v)", "9007199254740992"),
            ("missing+one", "NaN"),
            ("bad*one", "NaN"),
            ("empty+one", "NaN"),
            ("huge*one", "Infinity"),
            ("tiny*two", "0"),
        ] {
            arithmetic_controls(
                &selected_child_program(version, expression).unwrap(),
                &source,
                expected,
            );
        }
    }
}

#[test]
fn b24_numeric_composition_and_modern_controls() {
    let source = Document::from_parsed(parse_document("urn:b24:composition", b"<r><large>9007199254740993</large><one>1</one><tenth>0.1</tenth><fifth>0.2</fifth></r>", super::super::super::super::super::XML_LIMITS).unwrap()).unwrap();
    for (expression, legacy, modern) in [
        ("large + one", "9007199254740992", "9007199254740994"),
        ("large - one", "9007199254740991", "9007199254740992"),
        ("large * one", "9007199254740992", "9007199254740993"),
        ("tenth + fifth", "0.30000000000000004", "0.3"),
        ("(large + one) - large", "0", "1"),
        ("(tenth + fifth) - tenth", "0.20000000000000004", "0.2"),
    ] {
        for (version, expected) in [("1.0", legacy), ("3.0", modern)] {
            arithmetic_controls(
                &ordinary_modulo_program(version, expression),
                &source,
                expected,
            );
        }
    }
}
