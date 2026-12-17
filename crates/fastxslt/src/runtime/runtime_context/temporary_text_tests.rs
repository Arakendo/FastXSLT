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
