//! Selected node/literal arithmetic integration and control regressions.
use super::*;

#[test]
fn selected_b26_child_integer_addition() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><div>2</div><div>99</div><a>1<!--ignore--><b>2</b></a><p:only>7</p:only><bad>word</bad><space> &#x9;2&#xA; </space><nbsp>&#xA0;2&#xA0;</nbsp><plus>+2</plus></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("div +3", "5"),
            ("3+div", "5"),
            ("div+-3", "-1"),
            ("-3+div", "-1"),
            ("a+1", "13"),
            ("space+1", "3"),
            ("bad+1", "NaN"),
            ("nbsp+1", "NaN"),
            ("plus+1", "NaN"),
            ("missing+1", "NaN"),
            ("only+1", "NaN"),
            ("div+2147483647", "2147483649"),
        ] {
            let compiled = selected_child_program(version, expression).unwrap();
            measured_controls(
                &compiled,
                &source,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::ResultNode,
                ],
            );
            if !expression.starts_with("missing") && !expression.starts_with("only") {
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XdmStringValueNode],
                );
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "string-cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
            }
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
            "@a+3",
            "p:a+3",
            "a/b+3",
            "a+3.5",
            "a++3",
            "a+2147483648",
            "a+1+2",
            "a+$v",
            "a*3",
        ] {
            assert_eq!(
                selected_child_program(version, excluded)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b26_wildcard_integer_addition() {
    for version in ["1.0", "2.0", "3.0"] {
        for (xml, expected) in [
            (
                "<r x='99'>skip<!--ignore--><?pi ignore?><a>2</a><b>90</b></r>",
                "5",
            ),
            ("<r xmlns:p='urn:p'><p:a>2</p:a><b>90</b></r>", "5"),
            ("<r><a>1<b>2</b></a></r>", "15"),
            ("<r><a>bad</a><b>2</b></r>", "NaN"),
            ("<r>2<!--ignore--></r>", "NaN"),
        ] {
            let source = super::super::source_numbers::input(xml);
            for expression in ["* +3", "3+*"] {
                let compiled = selected_child_program(version, expression).unwrap();
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XPathOperation,
                        WorkDomain::ResultNode,
                    ],
                );
                if xml.contains("<a>") || xml.contains("<p:a>") {
                    measured_controls(
                        &compiled,
                        &source,
                        expected,
                        &[WorkDomain::XdmStringValueNode],
                    );
                }
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
        }
        let source = super::super::source_numbers::input("<r><a>2</a></r>");
        for expression in ["*+-3", "-3+*"] {
            assert_eq!(
                execute(
                    &selected_child_program(version, expression).unwrap(),
                    &source,
                    "negative",
                    &mut InvocationControl::unbounded()
                )
                .unwrap(),
                "-1"
            );
        }
        for excluded in [
            "@*+3",
            "p:*+3",
            "*/a+3",
            "*+3.5",
            "*++3",
            "*+2147483648",
            "*+1+2",
            "*+$v",
            "* *3",
        ] {
            assert_eq!(
                selected_child_program(version, excluded)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b26_attribute_integer_subtraction() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p' div='8' n-1='6' div-5='99' bad='word' space=' 8 ' plus='+8' p:only='8'/>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("@div - 5", "3"),
            ("@div -5", "3"),
            ("@div - -2", "10"),
            ("@n-1 - 5", "1"),
            ("@div-5", "99"),
            ("@space -5", "3"),
            ("@bad -5", "NaN"),
            ("@plus -5", "NaN"),
            ("@missing -5", "NaN"),
            ("@only -5", "NaN"),
            ("@div - -2147483648", "2147483656"),
        ] {
            let compiled = selected_child_program(version, expression).unwrap();
            measured_controls(
                &compiled,
                &source,
                expected,
                &[WorkDomain::XPathNodeVisit, WorkDomain::ResultNode],
            );
            if expression != "@div-5" {
                measured_controls(&compiled, &source, expected, &[WorkDomain::XPathOperation]);
            }
            if !expression.starts_with("@missing") && !expression.starts_with("@only") {
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XdmStringValueNode],
                );
            }
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
            "5 - @div",
            "@p:div -5",
            "a/@div -5",
            "@div -5.5",
            "@div -+5",
            "@div -2147483648",
            "@div -1 -2",
            "@div -$v",
            "@div+5",
        ] {
            assert_eq!(
                selected_child_program(version, excluded)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b26_wildcard_attribute_subtraction() {
    for version in ["1.0", "2.0", "3.0"] {
        for (xml, expected) in [
            ("<r a='8'/>", "3"),
            ("<r a='8' b='8'/>", "3"),
            ("<r xmlns:p='urn:p' p:a='8'/>", "3"),
            ("<r xmlns:p='urn:p'><a>8</a></r>", "NaN"),
            ("<r a='bad'/>", "NaN"),
            ("<r a=''/>", "NaN"),
        ] {
            let source = super::super::source_numbers::input(xml);
            for expression in ["@*-5", "@* - 5"] {
                let compiled = selected_child_program(version, expression).unwrap();
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[
                        WorkDomain::XPathNodeVisit,
                        WorkDomain::XPathOperation,
                        WorkDomain::ResultNode,
                    ],
                );
                if xml.contains("a='") {
                    measured_controls(
                        &compiled,
                        &source,
                        expected,
                        &[WorkDomain::XdmStringValueNode],
                    );
                }
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
        }
        for excluded in [
            "5 - @*",
            "@p:* -5",
            "a/@* -5",
            "@* -5.5",
            "@* -+5",
            "@* -2147483648",
            "@* -1 -2",
            "@* -$v",
            "@*+5",
        ] {
            assert_eq!(
                selected_child_program(version, excluded)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b26_integer_child_subtraction() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><div>8</div><div>99</div><div-2>3</div-2><a>1<b>2</b></a><bad>word</bad><p:only>8</p:only></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("16-div", "8"),
            ("16 - div", "8"),
            ("16-div-2", "13"),
            ("25-*", "17"),
            ("-3-div", "-11"),
            ("16-a", "4"),
            ("16-bad", "NaN"),
            ("16-missing", "NaN"),
            ("16-only", "NaN"),
            ("-2147483648-div", "-2147483656"),
        ] {
            let compiled = selected_child_program(version, expression).unwrap();
            measured_controls(
                &compiled,
                &source,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::ResultNode,
                ],
            );
            if !expression.ends_with("missing") && !expression.ends_with("only") {
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XdmStringValueNode],
                );
            }
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathNodeVisit, 0)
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
            "16-@div",
            "16-p:div",
            "16-a/b",
            "16.5-div",
            "+16-div",
            "2147483648-div",
            "16-div -2",
            "16-$v",
            "16*div",
        ] {
            assert_eq!(
                selected_child_program(version, excluded)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b26_integer_child_division() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><div>6</div><div>99</div><zero>0</zero><negzero>-0</negzero><bad>word</bad><p:only>6</p:only></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("54 div*", "9"),
            ("54 div div", "9"),
            ("-54 div div", "-9"),
            ("1 div div", "0.16666666666666666"),
            ("54 div zero", "Infinity"),
            ("54 div negzero", "-Infinity"),
            ("0 div zero", "NaN"),
            ("54 div bad", "NaN"),
            ("54 div missing", "NaN"),
            ("54 div only", "NaN"),
        ] {
            let compiled = selected_child_program(version, expression).unwrap();
            measured_controls(
                &compiled,
                &source,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::ResultNode,
                ],
            );
            if !expression.ends_with("missing") && !expression.ends_with("only") {
                measured_controls(
                    &compiled,
                    &source,
                    expected,
                    &[WorkDomain::XdmStringValueNode],
                );
            }
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XPathOperation, 0)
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
            "54 div @div",
            "54 div p:div",
            "54 div a/b",
            "54.5 div div",
            "+54 div div",
            "2147483648 div div",
            "54 div div div div",
            "54 div $v",
            "54 mod div",
        ] {
            assert_eq!(
                selected_child_program(version, excluded)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}

#[test]
fn selected_b26_child_product_integer_difference() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><attribute>3</attribute><attribute>99</attribute><div>8</div><div>99</div><zero>0</zero><bad>word</bad><p:only>8</p:only></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("attribute*(div - 4)", "12"),
            ("attribute * (div -4)", "12"),
            ("attribute*(div - -4)", "36"),
            ("div*(attribute - 4)", "-8"),
            ("zero*(div - 4)", "0"),
            ("zero*(bad - 4)", "NaN"),
            ("attribute*(missing - 4)", "NaN"),
            ("missing*(div - 4)", "NaN"),
            ("attribute*(only - 4)", "NaN"),
        ] {
            let compiled = selected_child_program(version, expression).unwrap();
            measured_controls(
                &compiled,
                &source,
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::XdmStringValueNode,
                    WorkDomain::ResultNode,
                ],
            );
            for at in [0, 1] {
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, at)
                    )
                    .unwrap_err()
                    .contains("FXCT0001")
                );
            }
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
            "*(div - 4)",
            "attribute*(* - 4)",
            "@attribute*(div - 4)",
            "attribute*(@div - 4)",
            "attribute*(div +4)",
            "attribute*(div -4.5)",
            "attribute*(div -2147483648)",
            "attribute*((div -4))",
            "(attribute*(div -4))",
            "(div -4)*attribute",
            "attribute*(div -4)*div",
        ] {
            assert_eq!(
                selected_child_program(version, excluded)
                    .unwrap_err()
                    .category,
                FailureCategory::Unsupported,
                "{excluded}"
            );
        }
    }
}
