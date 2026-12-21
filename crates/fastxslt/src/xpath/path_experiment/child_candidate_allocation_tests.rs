use super::super::descendant_nodes;
use super::*;
use crate::execution_control_experiment::{CancellationToken, ControlFailure, WorkLimits};

#[test]
fn named_child_refusal_allocation_is_independent_of_parent_width() {
    let visits = WorkDomain::XPathNodeVisit;
    let relative = parse_xslt10_location_path("note", location()).unwrap();
    let absolute = parse_xslt10_location_path("/doc/chapter/note", location()).unwrap();
    let mut observations = Vec::new();
    for width in [64, 65_536] {
        let xml = format!("<doc><chapter>{}</chapter></doc>", "<note/>".repeat(width));
        let document = Document::from_parsed(
            parse_document(
                "memory:wide-chapter.xml",
                xml.as_bytes(),
                ParseLimits {
                    max_events: 4 * width + 16,
                    max_depth: 4,
                },
            )
            .unwrap(),
        )
        .unwrap();
        let doc = document.children(document.document_node())[0];
        let chapter = document.children(doc)[0];
        assert_eq!(document.children(chapter).len(), width);
        let mut peaks = Vec::new();
        for (path, limit, cancel) in [
            (&relative, 0, false),
            (&relative, 0, true),
            (&absolute, 2, false),
        ] {
            let token = CancellationToken::new();
            if cancel {
                token.cancel();
            }
            let mut control = InvocationControl::new(
                token,
                WorkLimits {
                    xpath_node_visits: if cancel { usize::MAX } else { limit },
                    ..WorkLimits::unbounded()
                },
            );
            let expected = if cancel {
                ControlFailure::Cancelled { domain: visits }
            } else {
                ControlFailure::BudgetExhausted {
                    domain: visits,
                    limit,
                    consumed: limit,
                    attempted: 1,
                }
            };
            let stats = allocation_counter::measure(|| {
                assert_eq!(
                    evaluate_location_path_controlled(&document, chapter, path, &mut control),
                    Err(expected)
                );
            });
            assert_eq!(control.consumed(visits), limit);
            assert_eq!(stats.bytes_current, 0);
            println!(
                "child-axis-allocation width={width} steps={} precancelled={cancel} expected={expected:?} consumed={limit} peak={} total={} count={}",
                path.steps.len(),
                stats.bytes_max,
                stats.bytes_total,
                stats.count_total
            );
            peaks.push(stats.bytes_max);
        }
        observations.push(peaks);
    }
    assert_eq!(observations[0], observations[1]);
}

#[test]
fn rejected_descendant_walk_borrows_wide_sibling_lists() {
    let visits = WorkDomain::XPathNodeVisit;
    let mut observations = Vec::new();
    for width in [64, 65_536] {
        let xml = format!("<doc>{}</doc>", "<n/>".repeat(width));
        let document = Document::from_parsed(
            parse_document(
                "memory:wide.xml",
                xml.as_bytes(),
                ParseLimits {
                    max_events: 4 * width + 16,
                    max_depth: 4,
                },
            )
            .unwrap(),
        )
        .unwrap();
        let root = document.document_node();
        let doc = document.children(root)[0];
        let mut peaks = Vec::new();
        for (start, limit) in [(doc, 0), (root, 1)] {
            for cancel in [false, true] {
                let (mut control, expected) = if cancel {
                    (
                        InvocationControl::unbounded().cancelling_on_charge(visits, limit),
                        ControlFailure::Cancelled { domain: visits },
                    )
                } else {
                    (
                        InvocationControl::new(
                            CancellationToken::new(),
                            WorkLimits {
                                xpath_node_visits: limit,
                                ..WorkLimits::unbounded()
                            },
                        ),
                        ControlFailure::BudgetExhausted {
                            domain: visits,
                            limit,
                            consumed: limit,
                            attempted: 1,
                        },
                    )
                };
                let stats = allocation_counter::measure(|| {
                    assert_eq!(
                        descendant_nodes(&document, start, &mut control),
                        Err(expected)
                    );
                });
                assert_eq!(stats.bytes_current, 0);
                assert_eq!(control.consumed(visits), limit);
                peaks.push(stats.bytes_max);
            }
        }
        println!("width={width}, peaks={peaks:?}");
        observations.push(peaks);
    }
    assert_eq!(observations[0], observations[1]);
}

#[test]
fn descendant_walk_charges_visible_preorder_once() {
    let document = Document::from_parsed(
        parse_document(
            "memory:preorder.xml",
            b"<r a='x'><a><b/>text</a><!--c--><d/></r>",
            ParseLimits {
                max_events: 32,
                max_depth: 8,
            },
        )
        .unwrap(),
    )
    .unwrap();
    let root = document.document_node();
    let r = document.children(root)[0];
    let children = document.children(r);
    let nested = document.children(children[0]);
    let order = [
        r,
        children[0],
        nested[0],
        nested[1],
        children[1],
        children[2],
    ];
    for limit in [order.len() - 1, order.len()] {
        let mut control = InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                xpath_node_visits: limit,
                ..WorkLimits::unbounded()
            },
        );
        let result = descendant_nodes(&document, root, &mut control);
        if limit == order.len() {
            assert_eq!(result.unwrap(), order);
        } else {
            assert_eq!(
                result,
                Err(ControlFailure::BudgetExhausted {
                    domain: WorkDomain::XPathNodeVisit,
                    limit,
                    consumed: limit,
                    attempted: 1,
                })
            );
        }
        assert_eq!(control.consumed(WorkDomain::XPathNodeVisit), limit);
    }
}

#[test]
fn qualified_attribute_refusal_allocation_is_independent_of_owner_width() {
    use std::fmt::Write;
    let visits = WorkDomain::XPathNodeVisit;
    let path = parse_qualified_child_path("@p:key", location(), |prefix| {
        (prefix == "p").then(|| "urn:key".to_owned())
    })
    .unwrap();
    let all = parse_xslt10_location_path("@*", location()).unwrap();
    let mut observations = Vec::new();
    for width in [32, 4096] {
        let mut xml = String::from("<r xmlns:q='urn:key'");
        for i in 1..width {
            write!(xml, " a{i}='x'").unwrap();
        }
        xml.push_str(" q:key='42'/>");
        let document = Document::from_parsed(
            parse_document(
                "memory:attributes",
                xml.as_bytes(),
                ParseLimits {
                    max_depth: 4,
                    max_events: width * 4 + 16,
                },
            )
            .unwrap(),
        )
        .unwrap();
        let owner = document.children(document.document_node())[0];
        let attributes = document.attributes(owner);
        assert_eq!(attributes.len(), width);
        let mut peaks = Vec::new();
        for (limit, cancel) in [(0, false), (0, true), (width - 1, false), (width - 1, true)] {
            let (mut control, expected) = if cancel {
                (
                    InvocationControl::unbounded().cancelling_on_charge(visits, limit),
                    ControlFailure::Cancelled { domain: visits },
                )
            } else {
                (
                    InvocationControl::new(
                        CancellationToken::new(),
                        WorkLimits {
                            xpath_node_visits: limit,
                            ..WorkLimits::unbounded()
                        },
                    ),
                    ControlFailure::BudgetExhausted {
                        domain: visits,
                        limit,
                        consumed: limit,
                        attempted: 1,
                    },
                )
            };
            let stats = allocation_counter::measure(|| {
                assert_eq!(
                    evaluate_location_path_controlled(&document, owner, &path, &mut control),
                    Err(expected)
                );
            });
            assert_eq!(stats.bytes_current, 0);
            assert_eq!(control.consumed(visits), limit);
            peaks.push(stats.bytes_max);
        }
        println!("attribute width={width} peaks={peaks:?}");
        observations.push(peaks);
        let mut exact = InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                xpath_node_visits: width,
                ..WorkLimits::unbounded()
            },
        );
        assert_eq!(
            evaluate_location_path_controlled(&document, owner, &path, &mut exact).unwrap(),
            &attributes[width - 1..]
        );
        assert_eq!(exact.consumed(visits), width);
        assert_eq!(evaluate_location_path(&document, owner, &all), attributes);
    }
    assert_eq!(observations[0], observations[1]);
}

#[test]
fn preceding_sibling_refusal_allocation_is_independent_of_parent_width() {
    let path = parse_xslt10_location_path("preceding-sibling::*[1]", location()).unwrap();
    let visits = WorkDomain::XPathNodeVisit;
    let mut observations = Vec::new();
    for width in [64, 65_536] {
        let xml = format!("<r>{}</r>", "<s/>".repeat(width));
        let document = Document::from_parsed(
            parse_document(
                "memory:siblings",
                xml.as_bytes(),
                ParseLimits {
                    max_events: 4 * width + 16,
                    max_depth: 4,
                },
            )
            .unwrap(),
        )
        .unwrap();
        let root = document.children(document.document_node())[0];
        let context = document.children(root)[width - 1];
        let mut peaks = Vec::new();
        for cancel in [false, true] {
            let token = CancellationToken::new();
            let expected = if cancel {
                token.cancel();
                ControlFailure::Cancelled { domain: visits }
            } else {
                ControlFailure::BudgetExhausted {
                    domain: visits,
                    limit: 0,
                    consumed: 0,
                    attempted: 1,
                }
            };
            let mut control = InvocationControl::new(
                token,
                WorkLimits {
                    xpath_node_visits: 0,
                    ..WorkLimits::unbounded()
                },
            );
            let stats = allocation_counter::measure(|| {
                assert_eq!(
                    evaluate_location_path_controlled(&document, context, &path, &mut control),
                    Err(expected)
                );
            });
            assert_eq!(control.consumed(visits), 0);
            assert_eq!(stats.bytes_current, 0);
            peaks.push(stats.bytes_max);
        }
        println!("preceding width={width} peaks={peaks:?}");
        observations.push(peaks);
    }
    assert_eq!(observations[0], observations[1]);
}

#[test]
fn nested_prefix_scratch_is_independent_of_attribute_length() {
    let path = parse_location_path("level[name[starts-with(@first,'雪')]]", location()).unwrap();
    let mut peaks = Vec::new();
    for width in [64, 65_536] {
        let xml = format!(
            "<r><level><name first='雪{}'/></level></r>",
            "a".repeat(width)
        );
        let document = Document::from_parsed(
            parse_document(
                "memory:prefix",
                xml.as_bytes(),
                ParseLimits {
                    max_events: 32,
                    max_depth: 8,
                },
            )
            .unwrap(),
        )
        .unwrap();
        let root = document.children(document.document_node())[0];
        let mut control = InvocationControl::unbounded();
        let stats = allocation_counter::measure(|| {
            assert_eq!(
                evaluate_location_path_controlled(&document, root, &path, &mut control).unwrap(),
                document.children(root)
            );
        });
        assert_eq!(stats.bytes_current, 0);
        peaks.push(stats.bytes_max);
    }
    println!("nested prefix scratch {peaks:?}");
    assert_eq!(peaks[0], peaks[1]);
}

#[test]
fn child_literal_comparisons_do_not_copy_the_compared_payload() {
    let path = parse_xslt10_location_path("v[n='short']", location()).unwrap();
    let mut peaks = Vec::new();
    for width in [64, 65536] {
        let xml = format!("<r><v><n>short<b>{}</b></n></v></r>", "x".repeat(width));
        let doc = Document::from_parsed(
            parse_document(
                "memory:compare",
                xml.as_bytes(),
                ParseLimits {
                    max_events: 20,
                    max_depth: 8,
                },
            )
            .unwrap(),
        )
        .unwrap();
        let root = doc.children(doc.document_node())[0];
        let mut control = InvocationControl::unbounded();
        let stats = allocation_counter::measure(|| {
            assert!(
                evaluate_location_path_controlled(&doc, root, &path, &mut control)
                    .unwrap()
                    .is_empty()
            );
        });
        assert_eq!(stats.bytes_current, 0);
        peaks.push(stats.bytes_max);
    }
    println!("child comparison peaks {peaks:?}");
    assert_eq!(peaks[0], peaks[1]);
}
