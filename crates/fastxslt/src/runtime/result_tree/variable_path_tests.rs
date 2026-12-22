use super::super::{
    MultipleMatchPolicy, compile_resource,
    runtime_context::{RuntimeGlobals, TemporaryNodeKind, materialize_parentless_with},
};
use super::*;
use crate::execution_control_experiment::{CancellationToken, WorkLimits};
use crate::resources::{ResourceLimits, ResourceSetBuilder};
use crate::xml::quick_xml_experiment::{ParseLimits, parse_document};
use crate::xpath::path_experiment::parse_location_path;
use std::cell::RefCell;

fn limited(bytes: usize) -> InvocationControl {
    InvocationControl::new(
        CancellationToken::new(),
        WorkLimits {
            result_text_bytes: bytes,
            ..WorkLimits::unbounded()
        },
    )
}

#[test]
fn variable_path_prefix_is_charged_before_copy() {
    let mut resources = ResourceSetBuilder::new(ResourceLimits::new(1, 1024, 1024));
    resources.admit("memory:path.xsl", br#"<xsl:stylesheet xmlns:xsl="http://www.w3.org/1999/XSL/Transform" version="1.0"><xsl:template match="/"><out/></xsl:template></xsl:stylesheet>"#.to_vec()).unwrap();
    let snapshot = resources.seal();
    let program = compile_resource(&snapshot, "memory:path.xsl").unwrap();
    let doc = Document::from_parsed(
        parse_document(
            "memory:source",
            "<r><v>水</v><v>ignored</v></r>".as_bytes(),
            ParseLimits {
                max_depth: 5,
                max_events: 24,
            },
        )
        .unwrap(),
    )
    .unwrap();
    let root = doc.document_node();
    let location = doc.location(root);
    let path = parse_location_path("r/v", location.clone()).unwrap();
    let inputs = SequenceInputs {
        initializing_globals: None,
        program: &program,
        source: Some(&doc),
        request_id: "prefix",
        globals: &RuntimeGlobals::default(),
        multiple_match_policy: MultipleMatchPolicy::UseLast,
        document_rooted_matches: RefCell::default(),
        key_indexes: RefCell::default(),
        complete_atomic_frame_clones: false,
        resource_snapshot: None,
        denied_resources: None,
        dynamic_documents: &RefCell::default(),
    };
    #[cfg(feature = "allocation-observation")]
    let mut peaks = Vec::new();
    for size in [1024, 1_048_576] {
        let mut variables = RuntimeVariables::default();
        let tree = materialize_parentless_with(
            || TemporaryNodeKind::Text("x".repeat(size)),
            "prefix",
            &mut InvocationControl::unbounded(),
        )
        .unwrap();
        variables.bind_temporary_tree("dir".into(), tree);
        let context = AttributeContext {
            retains_attribute: true,
            namespace_focus: None,
            inputs: &inputs,
            variables: &variables,
            focus_position: 1,
            focus_size: 1,
            context_name: None,
            context_value: None,
            source_focus: Some((&doc, root)),
            request_id: "prefix",
        };
        let run = |control: &mut InvocationControl| {
            materialize_variable_and_path_avt("dir", "/", &path, location, &context, control)
        };
        let mut denied = limited(1);
        let reject = || {
            let err = run(&mut denied).unwrap_err();
            assert_eq!(err.work_domain, Some(WorkDomain::ResultTextByte));
            assert_eq!(err.code, "FXCT0002");
        };
        #[cfg(feature = "allocation-observation")]
        {
            let stats = allocation_counter::measure(reject);
            assert_eq!(stats.bytes_current, 0);
            peaks.push(stats.bytes_max);
        }
        #[cfg(not(feature = "allocation-observation"))]
        {
            let mut reject = reject;
            reject();
        }
        assert_eq!(denied.consumed(WorkDomain::XdmStringValueNode), 1);
        assert_eq!(denied.consumed(WorkDomain::XPathNodeVisit), 0);
        for domain in [
            WorkDomain::XdmStringValueNode,
            WorkDomain::ResultTextByte,
            WorkDomain::XPathNodeVisit,
        ] {
            let mut control = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
            let error = run(&mut control).unwrap_err();
            assert_eq!(error.code, "FXCT0001");
            assert_eq!(error.work_domain, Some(domain));
        }
        let expected = format!("{}/水", "x".repeat(size));
        assert_eq!(
            run(&mut limited(expected.len() - 1)).unwrap_err().code,
            "FXCT0002"
        );
        assert_eq!(run(&mut limited(expected.len())).unwrap(), expected);
    }
    #[cfg(feature = "allocation-observation")]
    {
        println!("variable prefix refusal peaks {peaks:?}");
        assert_eq!(peaks[0], peaks[1]);
    }
}
