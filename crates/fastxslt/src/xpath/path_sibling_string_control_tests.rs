//! B25-C03: shared sibling/descendant equality retains invocation control.
use super::*;
use crate::execution_control_experiment::{CancellationToken, ControlFailure, WorkLimits};

#[test]
fn sibling_descendant_string_semantics_and_controls() {
    for (xml, matches) in [
        ("<r><a><d>target</d></a><b>target</b></r>", true),
        (
            "<r><a><d>miss</d><e>target</e></a><b>other</b><c>target</c></r>",
            true,
        ),
        (
            "<r xmlns:p='urn:p'><a><p:d>tar<e>get</e></p:d></a><p:b>target</p:b></r>",
            true,
        ),
        ("<r><a><d/></a><b/></r>", true),
        ("<r><a><d>03</d></a><b>3</b></r>", false),
        ("<r><a><d>target</d></a></r>", false),
        ("<r><a/><b>target</b></r>", false),
        ("<r><a>target</a><b>target</b></r>", false),
        (
            "<r><a><d>tar<!--ignored--><?pi ignored?>get</d></a><b>target</b></r>",
            true,
        ),
    ] {
        let doc = Document::from_parsed(
            parse_document(
                "memory:c03.xml",
                xml.as_bytes(),
                ParseLimits {
                    max_events: 100,
                    max_depth: 10,
                },
            )
            .unwrap(),
        )
        .unwrap();
        let root = doc.children(doc.document_node())[0];
        for expression in [
            "a[following-sibling::*=descendant::*]",
            "a[descendant::*=following-sibling::*]",
        ] {
            let path = parse_location_path(expression, location()).unwrap();
            let mut measured = InvocationControl::unbounded();
            let expected =
                evaluate_location_path_controlled(&doc, root, &path, &mut measured).unwrap();
            assert_eq!(!expected.is_empty(), matches, "{expression}: {xml}");
            for domain in [
                WorkDomain::XPathNodeVisit,
                WorkDomain::XPathOperation,
                WorkDomain::XdmStringValueNode,
            ] {
                let amount = measured.consumed(domain);
                if amount == 0 {
                    continue;
                }
                for limit in [0, amount - 1, amount] {
                    let mut limits = WorkLimits::unbounded();
                    match domain {
                        WorkDomain::XPathNodeVisit => limits.xpath_node_visits = limit,
                        WorkDomain::XPathOperation => limits.xpath_operations = limit,
                        WorkDomain::XdmStringValueNode => limits.xdm_string_value_nodes = limit,
                        _ => unreachable!(),
                    }
                    let mut control = InvocationControl::new(CancellationToken::new(), limits);
                    let result = evaluate_location_path_controlled(&doc, root, &path, &mut control);
                    if limit == amount {
                        assert_eq!(result.unwrap(), expected);
                    } else {
                        assert!(
                            matches!(result, Err(ControlFailure::BudgetExhausted { domain: actual, .. }) if actual == domain)
                        );
                    }
                }
                for at in [0, amount - 1] {
                    let mut control =
                        InvocationControl::unbounded().cancelling_on_charge(domain, at);
                    assert!(
                        matches!(evaluate_location_path_controlled(&doc, root, &path, &mut control),
                        Err(ControlFailure::Cancelled { domain: actual }) if actual == domain)
                    );
                }
            }
            if matches {
                assert!(measured.consumed(WorkDomain::XdmStringValueNode) > 0);
            }
            assert_eq!(evaluate_location_path(&doc, root, &path), expected);
        }
    }
}

#[test]
fn outer_context_string_comparisons_charge_both_subtrees() {
    let doc = Document::from_parsed(
        parse_document(
            "memory:outer.xml",
            b"<r><peer><a>T</a></peer><center><b>T</b></center></r>",
            ParseLimits {
                max_events: 24,
                max_depth: 8,
            },
        )
        .unwrap(),
    )
    .unwrap();
    let root = doc.children(doc.document_node())[0];
    let center = doc.children(root)[1];
    let domain = WorkDomain::XdmStringValueNode;
    for (predicate, count) in [
        (". = current()", 2),
        ("not(. = current()/ancestor-or-self::*)", 0),
    ] {
        let path = parse_xslt10_location_path(
            &format!("ancestor::*[count(child::*) > 1]/*[{predicate}]"),
            location(),
        )
        .unwrap();
        // Both candidates equal the outer node by string value. Each comparison
        // traverses three nodes on each side before the equality short circuit.
        for limit in [0, 11, 12] {
            let mut limits = WorkLimits::unbounded();
            limits.xdm_string_value_nodes = limit;
            let mut control = InvocationControl::new(CancellationToken::new(), limits);
            let result = evaluate_location_path_controlled(&doc, center, &path, &mut control);
            if limit == 12 {
                assert_eq!(result.unwrap().len(), count);
                assert_eq!(control.consumed(domain), 12);
            } else {
                assert!(
                    matches!(result,Err(ControlFailure::BudgetExhausted{domain:actual,..}) if actual==domain)
                );
            }
        }
        for at in [0, 5, 11] {
            let mut control = InvocationControl::unbounded().cancelling_on_charge(domain, at);
            assert!(
                matches!(evaluate_location_path_controlled(&doc,center,&path,&mut control), Err(ControlFailure::Cancelled{domain:actual}) if actual==domain)
            );
        }
        assert_eq!(evaluate_location_path(&doc, center, &path).len(), count);
    }
}
