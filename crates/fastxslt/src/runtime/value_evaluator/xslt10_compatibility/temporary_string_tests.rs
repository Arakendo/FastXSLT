use super::super::{ResultNode, append_text};
use super::{InvocationControl, WorkDomain, runtime_context, temporary_string};
use crate::execution_control_experiment::{CancellationToken, WorkLimits};
use runtime_context::{TemporaryNodeKind, TemporaryTree, materialize_parentless_with};

fn text_tree(value: String) -> TemporaryTree {
    materialize_parentless_with(
        || TemporaryNodeKind::Text(value),
        "tree",
        &mut InvocationControl::unbounded(),
    )
    .unwrap()
}

fn limited(bytes: usize) -> InvocationControl {
    InvocationControl::new(
        CancellationToken::new(),
        WorkLimits {
            result_text_bytes: bytes,
            ..WorkLimits::unbounded()
        },
    )
}

#[cfg(feature = "allocation-observation")]
#[test]
fn temporary_text_refusal_scratch_is_independent_of_payload() {
    let mut peaks = Vec::new();
    for size in [1024, 1_048_576] {
        let tree = text_tree("x".repeat(size));
        let mut control = limited(1);
        let mut result = vec![ResultNode::Text("previous".into())];
        let stats = allocation_counter::measure(|| {
            let value = temporary_string(&tree, "text", &mut control).unwrap();
            let err = append_text(&mut result, &value, "text", &mut control).unwrap_err();
            assert_eq!(err.code, "FXCT0002");
        });
        assert!(matches!(&result[..], [ResultNode::Text(s)] if s == "previous"));
        assert_eq!(stats.bytes_current, 0);
        peaks.push(stats.bytes_max);
    }
    println!("refusal peaks {peaks:?}");
    assert_eq!(peaks[0], peaks[1]);
}

#[test]
fn temporary_text_charges_before_borrow_and_coalesces_after_reuse() {
    let tree = text_tree("水".into());
    let domain = WorkDomain::XdmStringValueNode;
    let mut cancelled = InvocationControl::unbounded().cancelling_on_charge(domain, 0);
    assert_eq!(
        temporary_string(&tree, "text", &mut cancelled)
            .unwrap_err()
            .code,
        "FXCT0001"
    );
    let mut control = limited("水".len());
    let mut result = vec![ResultNode::Text("previous".into())];
    let value = temporary_string(&tree, "text", &mut control).unwrap();
    assert_eq!(control.consumed(domain), 1);
    append_text(&mut result, &value, "text", &mut control).unwrap();
    assert!(matches!(&result[..], [ResultNode::Text(s)] if s == "previous水"));
}
