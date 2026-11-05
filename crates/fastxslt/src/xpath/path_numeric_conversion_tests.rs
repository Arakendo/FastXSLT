//! B25-C02: numeric predicate conversion and controlled string-value access.
use super::*;
use crate::execution_control_experiment::{CancellationToken, ControlFailure, WorkLimits};

fn document(xml: &str) -> Document {
    Document::from_parsed(
        parse_document(
            "memory:numeric.xml",
            xml.as_bytes(),
            ParseLimits {
                max_events: 100,
                max_depth: 10,
            },
        )
        .unwrap(),
    )
    .unwrap()
}

#[test]
#[allow(
    clippy::float_cmp,
    reason = "XPath numeric equality is exact IEEE equality, including NaN"
)]
fn numeric_predicate_conversion_preserves_nan_and_xml_whitespace() {
    for (text, number) in [
        ("invalid", f64::NAN),
        ("", f64::NAN),
        (" \t\n", f64::NAN),
        (" 3 ", 3.0),
        ("03", 3.0),
        ("-0", -0.0),
        ("-2", -2.0),
        ("+3", f64::NAN),
        ("3e0", f64::NAN),
        ("\u{a0}3\u{a0}", f64::NAN),
    ] {
        for (op, expected) in [
            ("=", number == 3.0),
            ("!=", number != 3.0),
            ("<", number < 3.0),
            (">", number > 3.0),
            ("<=", number <= 3.0),
            (">=", number >= 3.0),
        ] {
            for (xml, operand) in [
                (format!("<r><a/><b>{text}</b></r>"), "following-sibling::*"),
                (format!("<r><a n='{text}'/></r>"), "@n"),
            ] {
                let doc = document(&xml);
                let root = doc.children(doc.document_node())[0];
                let reversed = match op {
                    "<" => ">",
                    ">" => "<",
                    "<=" => ">=",
                    ">=" => "<=",
                    x => x,
                };
                for predicate in [format!("{operand}{op}3"), format!("3{reversed}{operand}")] {
                    let expression = format!("a[{predicate}]");
                    let path = parse_location_path(&expression, location()).unwrap();
                    assert_eq!(
                        !evaluate_location_path(&doc, root, &path).is_empty(),
                        expected,
                        "{expression}, text={text:?}"
                    );
                }
            }
        }
        let doc = document(&format!("<r><a><b>{text}</b></a></r>"));
        for predicate in ["b=3", "3=b", "*=3", "3=*"] {
            let path = parse_location_path(&format!("a[{predicate}]"), location()).unwrap();
            assert_eq!(
                !evaluate_location_path(&doc, doc.children(doc.document_node())[0], &path)
                    .is_empty(),
                number == 3.0
            );
        }
    }
    let doc = document("<r><a/></r>");
    for predicate in [
        "following-sibling::*!=3",
        "3!=following-sibling::*",
        "@n!=3",
        "3!=@n",
        "b=3",
    ] {
        let path = parse_location_path(&format!("a[{predicate}]"), location()).unwrap();
        assert!(
            evaluate_location_path(&doc, doc.children(doc.document_node())[0], &path).is_empty()
        );
    }
}

#[test]
fn numeric_predicate_string_work_is_bounded_and_reusable() {
    for (xml, expression) in [
        (
            "<r><a/><b><c>invalid</c></b><d>3</d></r>",
            "a[following-sibling::*=3]",
        ),
        ("<r><a n='invalid'/></r>", "a[@n!=3]"),
        ("<r><a><b><c>3</c></b></a></r>", "a[b=3]"),
    ] {
        let doc = document(xml);
        let root = doc.children(doc.document_node())[0];
        let path = parse_location_path(expression, location()).unwrap();
        let mut measured = InvocationControl::unbounded();
        let expected = evaluate_location_path_controlled(&doc, root, &path, &mut measured).unwrap();
        assert_eq!(expected.len(), 1);
        let amount = measured.consumed(WorkDomain::XdmStringValueNode);
        assert!(amount > 0);
        for limit in [amount - 1, amount] {
            let mut control = InvocationControl::new(
                CancellationToken::new(),
                WorkLimits {
                    xdm_string_value_nodes: limit,
                    ..WorkLimits::unbounded()
                },
            );
            let result = evaluate_location_path_controlled(&doc, root, &path, &mut control);
            if limit == amount {
                assert_eq!(result.unwrap(), expected);
            } else {
                assert!(matches!(
                    result,
                    Err(ControlFailure::BudgetExhausted {
                        domain: WorkDomain::XdmStringValueNode,
                        ..
                    })
                ));
            }
        }
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmStringValueNode, 0);
        assert!(matches!(
            evaluate_location_path_controlled(&doc, root, &path, &mut cancelled),
            Err(ControlFailure::Cancelled {
                domain: WorkDomain::XdmStringValueNode
            })
        ));
        assert_eq!(evaluate_location_path(&doc, root, &path), expected);
    }
}
