//! Selected node/literal arithmetic integration and control regressions.
use super::*;

#[test]
fn selected_b26_child_integer_addition() {
    let source = super::super::source_numbers::input(
        "<r xmlns:p='urn:p'><div>2</div><div>99</div><a>1<!--ignore--><b>2</b></a><p:only>7</p:only><bad>word</bad><space> &#x9;2&#xA; </space><nbsp>&#xA0;2&#xA0;</nbsp><plus>+2</plus></r>",
    );
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("a+1+2", "15"),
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
            ("16-div -2", "6"),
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

#[test]
fn selected_b27_wildcard_difference_product() {
    for version in ["1.0", "2.0", "3.0"] {
        for (xml, expected) in [
            ("<r><a>6</a><a>99</a></r>", "12"),
            ("<r xmlns:p='urn:p'><p:a>6</p:a></r>", "12"),
            ("<r><a>0</a></r>", "0"),
            ("<r><a>bad</a></r>", "NaN"),
            ("<r a='6'>6<!--ignore--></r>", "NaN"),
        ] {
            let source = super::super::source_numbers::input(xml);
            for expression in ["(* - 4)**", "( * -4 ) * *"] {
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
        }
        let source = super::super::source_numbers::input("<r><a>6</a></r>");
        assert_eq!(
            execute(
                &selected_child_program(version, "(* - -4)**").unwrap(),
                &source,
                "signed",
                &mut InvocationControl::unbounded()
            )
            .unwrap(),
            "60"
        );
        for excluded in [
            "(* +4)**",
            "(* -4)*a",
            "(a -4)**",
            "(@* -4)**",
            "((* -4))**",
            "(* -4.5)**",
            "(* -2147483648)**",
            "(* -+4)**",
            "(* -4)**+1",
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
fn selected_b27_wildcard_difference_division() {
    for version in ["1.0", "2.0", "3.0"] {
        for (xml, expression, expected) in [
            ("<r><a>6</a><a>99</a></r>", "(* - 4) div 2", "1"),
            ("<r xmlns:p='urn:p'><p:a>6</p:a></r>", "(* - 4) div 2", "1"),
            ("<r><a>6</a></r>", "(* - -4) div 2", "5"),
            ("<r><a>6</a></r>", "(* - 4) div 0", "Infinity"),
            ("<r><a>2</a></r>", "(* - 4) div 0", "-Infinity"),
            ("<r><a>4</a></r>", "(* - 4) div 0", "NaN"),
            ("<r><a>5</a></r>", "(* - 4) div 3", "0.3333333333333333"),
            ("<r><a>bad</a></r>", "(* - 4) div 2", "NaN"),
            ("<r a='6'>6</r>", "(* - 4) div 2", "NaN"),
        ] {
            let source = super::super::source_numbers::input(xml);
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
                        .cancelling_on_charge(WorkDomain::XPathOperation, 1)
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
            "(* + 4) div 2",
            "(a - 4) div 2",
            "(@* - 4) div 2",
            "((* - 4)) div 2",
            "(* - 4) div 2 div 2",
            "(* - 4.5) div 2",
            "(* - 4) div 2.5",
            "(* - 4) div +2",
            "(* - 2147483648) div 2",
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
fn selected_b27_string_integer_division() {
    let source = super::super::source_numbers::input("<r/>");
    for version in ["1.0", "2.0", "3.0"] {
        for (expression, expected) in [
            ("' 6 ' div 2", "3"),
            ("' -6 ' div 2", "-3"),
            ("'6' div -2", "-3"),
            ("'1' div 3", "0.3333333333333333"),
            ("'1' div 0", "Infinity"),
            ("'-1' div 0", "-Infinity"),
            ("'0' div 0", "NaN"),
            ("'&#x9;6&#xA;' div 2", "3"),
        ] {
            let compiled = selected_child_program(version, expression).unwrap();
            measured_controls(&compiled, &source, expected, &[WorkDomain::ResultNode]);
        }
        for excluded in [
            "'+6' div 2",
            "'&#xA0;6' div 2",
            "'bad' div 2",
            "'6.5' div 2",
            "'6' div 2.5",
            "'6' div a",
            "('6' div 2)",
            "'6' div 2 div 2",
            "'6' div +2",
            "'2147483648' div 2",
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
fn selected_b27_string_child_product() {
    for version in ["1.0", "2.0", "3.0"] {
        for (xml, expected) in [
            ("<r><div>3</div><div>99</div></r>", "18"),
            ("<r><div>-2</div></r>", "-12"),
            ("<r><div> &#x9;3&#xA; </div></r>", "18"),
            ("<r><div>+3</div></r>", "NaN"),
            ("<r><div>&#xA0;3</div></r>", "NaN"),
            ("<r><div>bad</div></r>", "NaN"),
            ("<r div='3'><p:div xmlns:p='urn:p'>3</p:div></r>", "NaN"),
        ] {
            let source = super::super::source_numbers::input(xml);
            let compiled = selected_child_program(version, "' 6 '*div").unwrap();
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
            if xml.contains("<div>") {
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
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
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
            "'6' * *",
            "'6' * @div",
            "'6' * p:div",
            "div * '6'",
            "'6.5' * div",
            "'+6' * div",
            "'&#xA0;6' * div",
            "'bad' * div",
            "'6' * div * div",
            "('6' * div)",
            "'2147483648' * div",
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
fn selected_b27_decimal_integer_context_product() {
    for version in ["1.0", "2.0", "3.0"] {
        for (xml, expected) in [
            ("<r>6</r>", "30"),
            ("<r> &#x9;6&#xA; </r>", "30"),
            ("<r a='999'>1<!--99--><?pi 99?><b>2</b></r>", "60"),
            ("<r>-2</r>", "-10"),
            ("<r>+6</r>", "NaN"),
            ("<r>&#xA0;6</r>", "NaN"),
            ("<r a='6'/>", "NaN"),
        ] {
            let source = super::super::source_numbers::input(xml);
            let compiled = selected_child_program(version, "5.*.").unwrap();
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
            assert!(
                execute(
                    &compiled,
                    &source,
                    "cancel",
                    &mut InvocationControl::unbounded()
                        .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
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
        let source = super::super::source_numbers::input("<r>6</r>");
        for (expression, expected) in [("-5. * .", "-30"), ("0.*.", "0")] {
            let compiled = selected_child_program(version, expression).unwrap();
            measured_controls(&compiled, &source, expected, &[WorkDomain::XPathOperation]);
        }
        for excluded in [
            "5.5*.",
            "+5.*.",
            "5.*a",
            "5.*@a",
            ".*5.",
            "(5.*.)",
            "5.*.*.",
            "2147483648.*.",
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
fn selected_b27_decimal_integer_wildcard_addition() {
    for version in ["1.0", "2.0", "3.0"] {
        for (xml, expected) in [
            ("<r><a>6</a><b>99</b></r>", "11"),
            ("<r xmlns:p='urn:p'><p:a>6</p:a></r>", "11"),
            ("<r x='99'>99<a>1<!--99--><?pi 99?><b>2</b></a></r>", "17"),
            ("<r><a> &#x9;-2&#xA; </a></r>", "3"),
            ("<r><a>+6</a></r>", "NaN"),
            ("<r><a>&#xA0;6</a></r>", "NaN"),
            ("<r a='6'>6</r>", "NaN"),
        ] {
            let source = super::super::source_numbers::input(xml);
            let compiled = selected_child_program(version, "5.+*").unwrap();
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
                assert!(
                    execute(
                        &compiled,
                        &source,
                        "cancel",
                        &mut InvocationControl::unbounded()
                            .cancelling_on_charge(WorkDomain::XdmStringValueNode, 0)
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
        let source = super::super::source_numbers::input("<r><a>6</a></r>");
        let compiled = selected_child_program(version, "-5. + *").unwrap();
        measured_controls(&compiled, &source, "1", &[WorkDomain::XPathOperation]);
        for excluded in [
            "5.5+*",
            "+5.+*",
            "5.+a",
            "5.+@a",
            "*+5.",
            "(5.+*)",
            "5.+*+*",
            "2147483648.+*",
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
fn compact_context_addition_converts_element_string_values_as_xpath10_numbers() {
    let program = selected_child_program("1.0", ".+6").unwrap();
    for (xml, expected) in [
        ("<r>1<b>1</b></r>", "17"),
        ("<r> &#x9;-2.5&#xA; </r>", "3.5"),
        ("<r>+2</r>", "NaN"),
        ("<r>bad</r>", "NaN"),
        ("<r/>", "NaN"),
    ] {
        let input = super::super::source_numbers::input(xml);
        measured_controls(
            &program,
            &input,
            expected,
            &[
                WorkDomain::XPathNodeVisit,
                WorkDomain::XPathOperation,
                WorkDomain::XdmStringValueNode,
                WorkDomain::ResultTextByte,
            ],
        );
    }
    for expression in [".+1.5", ".+1+2", ".+1000000000000000"] {
        assert_eq!(
            selected_child_program("1.0", expression)
                .unwrap_err()
                .category,
            FailureCategory::Unsupported,
            "{expression}"
        );
    }
    assert_eq!(
        selected_child_program("2.0", ".+6").unwrap_err().category,
        FailureCategory::Unsupported
    );
}

#[test]
fn local_child_products_take_the_first_unqualified_child() {
    let sheet = r#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0">
<xsl:output method="text"/>
<xsl:template match="doc"><xsl:copy><xsl:variable name="area" select="width * depth"/><xsl:value-of select="$area"/></xsl:copy></xsl:template>
</xsl:stylesheet>"#;
    for profile in [false, true] {
        let program = compiler_program(sheet, profile);
        for (src, expected) in [
            (
                "<doc xmlns:p='urn:p'><p:width>100</p:width><width>-1.5</width><width>8</width><depth>4</depth></doc>",
                "-6",
            ),
            ("<doc><width>8</width></doc>", "NaN"),
            ("<doc><width>bad</width><depth>2</depth></doc>", "NaN"),
        ] {
            measured_controls(
                &program,
                &super::super::source_numbers::input(src),
                expected,
                &[
                    WorkDomain::XPathNodeVisit,
                    WorkDomain::XPathOperation,
                    WorkDomain::ResultTextByte,
                ],
            );
        }
    }
    for expression in [
        "width*depth*height",
        "@width * depth",
        "width * 2",
        "width * p:depth",
    ] {
        let bad = sheet.replace("width * depth", expression);
        assert_eq!(
            selected(&[(PRINCIPAL, &bad)]).unwrap_err().category,
            FailureCategory::Unsupported
        );
    }
}
