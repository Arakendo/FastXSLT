use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkLimits};
use crate::xml::quick_xml_experiment::{ParseLimits, parse_document};
use crate::xpath::path_experiment::parse_location_path;

#[test]
fn temporary_text_charges_before_materializing_payload() {
    let big = "x".repeat(65536);
    let xml = format!("<r><v>{big}</v><v>ignored</v></r>");
    let doc = Document::from_parsed(
        parse_document(
            "urn:temporary",
            xml.as_bytes(),
            ParseLimits {
                max_depth: 5,
                max_events: 24,
            },
        )
        .unwrap(),
    )
    .unwrap();
    let path = |s| parse_location_path(s, doc.location(doc.document_node()).clone()).unwrap();
    for (node, expected) in [
        (
            ConstructedNode::Xslt10SourcePathString(path("r/v")),
            big.as_str(),
        ),
        (
            ConstructedNode::Xslt10SourcePathString(path("r/absent")),
            "",
        ),
        (
            ConstructedNode::Xslt10ForEachText {
                select: path("r/v"),
                value: "xy".to_owned(),
            },
            "xyxy",
        ),
    ] {
        let run = |control: &mut InvocationControl| {
            materialize_temporary_nodes(std::slice::from_ref(&node), Some(&doc), "text", control)
        };
        let mut limits = WorkLimits::unbounded();
        limits.xdm_nodes = 0;
        let mut denied = InvocationControl::new(CancellationToken::new(), limits);
        let error = run(&mut denied).err().unwrap();
        assert_eq!(error.work_domain, Some(WorkDomain::XdmNode));
        assert!(denied.consumed(WorkDomain::XPathNodeVisit) > 0);
        assert_eq!(denied.consumed(WorkDomain::XdmStringValueNode), 0);
        let mut cancelled =
            InvocationControl::unbounded().cancelling_on_charge(WorkDomain::XdmNode, 0);
        assert_eq!(
            run(&mut cancelled).err().unwrap().work_domain,
            Some(WorkDomain::XdmNode)
        );
        assert_eq!(cancelled.consumed(WorkDomain::XdmStringValueNode), 0);
        let mut limits = WorkLimits::unbounded();
        limits.xdm_nodes = 1;
        let mut exact = InvocationControl::new(CancellationToken::new(), limits);
        let tree = run(&mut exact).unwrap();
        assert_eq!(exact.consumed(WorkDomain::XdmNode), 1);
        assert_eq!(
            temporary_tree_string_value(&tree, "text", &mut exact).unwrap(),
            expected
        );
    }
}

#[cfg(feature = "allocation-observation")]
#[test]
fn temporary_attribute_refusal_scratch_is_independent_of_width() {
    use super::super::result_tree::ResultAttribute;

    let name = |local| ExpandedName {
        namespace: None,
        local,
    };
    let element = |width: usize| ResultNode::Element {
        name: name("e".to_owned()),
        namespaces: Vec::new().into(),
        attributes: (0..width)
            .map(|i| ResultAttribute {
                name: name(format!("a{i}")),
                value: i.to_string(),
            })
            .collect(),
        children: Vec::new(),
    };
    let limited = |xdm_nodes| {
        InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                xdm_nodes,
                ..WorkLimits::unbounded()
            },
        )
    };
    let domain = WorkDomain::XdmNode;
    let mut peaks = Vec::new();
    for width in [64, 65_536] {
        let nodes = [element(width)];
        for (mut control, code) in [
            (limited(1), "FXCT0002"),
            (
                InvocationControl::unbounded().cancelling_on_charge(domain, 1),
                "FXCT0001",
            ),
        ] {
            let stats = allocation_counter::measure(|| {
                let failure =
                    materialize_result_nodes(&nodes, "temporary", &mut control).unwrap_err();
                assert_eq!(failure.code, code);
                assert_eq!(failure.work_domain, Some(domain));
            });
            assert_eq!(control.consumed(domain), 1);
            assert_eq!(stats.bytes_current, 0);
            println!("width={width} {code} peak={}", stats.bytes_max);
            peaks.push(stats.bytes_max);
        }
    }
    assert_eq!(peaks[..2], peaks[2..]);
    let mut exact = limited(3);
    let tree = materialize_result_nodes(&[element(2)], "temporary", &mut exact).unwrap();
    assert_eq!(exact.consumed(domain), 3);
    let TemporaryNodeKind::Element { attributes, .. } = &tree.nodes[tree.roots[0]].kind else {
        panic!("missing element")
    };
    assert_eq!(attributes.len(), 2);
    for (i, &id) in attributes.iter().enumerate() {
        assert!(
            matches!(&tree.nodes[id].kind, TemporaryNodeKind::Attribute{name,value} if name.local==format!("a{i}") && value==&i.to_string())
        );
    }
}

fn text_source(xml: &str) -> Document {
    Document::from_parsed(
        parse_document(
            "urn:joined",
            xml.as_bytes(),
            ParseLimits {
                max_depth: 8,
                max_events: 128,
            },
        )
        .unwrap(),
    )
    .unwrap()
}

#[cfg(feature = "allocation-observation")]
#[test]
fn joined_text_allocation_avoids_a_second_payload() {
    let size = 1_048_576;
    for count in [16, 1] {
        let child = format!("<v>{}</v>", "x".repeat(size / count));
        let doc = text_source(&format!("<r>{}</r>", child.repeat(count)));
        let root = doc.document_node();
        let path = parse_location_path("r/v", doc.location(root).clone()).unwrap();
        let mut control = InvocationControl::unbounded();
        let stats = allocation_counter::measure(|| {
            let tree =
                materialize_xslt10_for_each_text_tree(&doc, root, &path, "joined", &mut control)
                    .unwrap();
            assert!(
                matches!(&tree.nodes[tree.roots[0]].kind, TemporaryNodeKind::Text(text) if text.len() == size)
            );
        });
        println!(
            "children={count} total={} peak={}",
            stats.bytes_total, stats.bytes_max
        );
        assert_eq!(stats.bytes_current, 0);
        if count == 1 {
            assert!(stats.bytes_max < (size + 4096) as u64);
        }
    }
}

#[test]
fn joined_text_keeps_traversal_charges_and_drops_partial_values() {
    let doc = text_source("<r><v>A<b>β</b><!--skip--><?pi skip?></v><v/><v>水</v></r>");
    let root = doc.document_node();
    let path = parse_location_path("r/v", doc.location(root).clone()).unwrap();
    let run = |control: &mut InvocationControl| {
        materialize_xslt10_for_each_text_tree(&doc, root, &path, "joined", control)
    };
    let domain = WorkDomain::XdmStringValueNode;
    let mut measured = InvocationControl::unbounded();
    let tree = run(&mut measured).unwrap();
    let visits = measured.consumed(domain);
    assert_eq!(visits, 9);
    assert_eq!(measured.consumed(WorkDomain::XdmNode), 1);
    let mut denied = InvocationControl::new(
        CancellationToken::new(),
        WorkLimits {
            xdm_nodes: 0,
            ..WorkLimits::unbounded()
        },
    );
    assert_eq!(
        run(&mut denied).unwrap_err().work_domain,
        Some(WorkDomain::XdmNode)
    );
    assert_eq!(denied.consumed(domain), 0);
    let limit = |n| {
        InvocationControl::new(
            CancellationToken::new(),
            WorkLimits {
                xdm_string_value_nodes: n,
                ..WorkLimits::unbounded()
            },
        )
    };
    let mut cancel = InvocationControl::unbounded().cancelling_on_charge(domain, visits - 1);
    assert_eq!(run(&mut cancel).unwrap_err().code, "FXCT0001");
    assert_eq!(run(&mut limit(visits - 1)).unwrap_err().code, "FXCT0002");
    for result in [tree, run(&mut limit(visits)).unwrap()] {
        assert_eq!(
            temporary_tree_string_value(&result, "joined", &mut InvocationControl::unbounded())
                .unwrap(),
            "Aβ水"
        );
    }
}
