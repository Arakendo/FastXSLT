//! Root-only DOCTYPE lookup and refusal scratch, independent of the node writer.
use super::namespace_scope::{complete_element_prefix, complete_namespace_scope, doctype_prefix};
use super::{BudgetedString, InvocationControl};
#[cfg(feature = "allocation-observation")]
use super::{ResultNode, SemanticResult, scaling_measurement_tests, serialize_doctype};
use crate::xml::quick_xml_experiment::{ExpandedName, NamespaceBinding};

#[cfg(feature = "allocation-observation")]
#[test]
fn doctype_refusal_avoids_cloning_root_bindings() {
    let mut settings = scaling_measurement_tests::xml_settings();
    settings.doctype_system = Some("urn:doc".into());
    for qualified in [false, true] {
        let mut peaks = Vec::new();
        for size in [1024, 1_048_576] {
            let uri = "a".repeat(size);
            let result = SemanticResult {
                children: vec![ResultNode::Element {
                    name: ExpandedName {
                        namespace: qualified.then(|| uri.clone()),
                        local: "root".into(),
                    },
                    namespaces: vec![NamespaceBinding {
                        prefix: Some("p".into()),
                        namespace: uri,
                    }]
                    .into(),
                    attributes: Vec::new(),
                    children: Vec::new(),
                }],
            };
            let marker = "<!DOCTYPE ";
            let mut control = InvocationControl::unbounded();
            let mut output = BudgetedString::new(marker.len(), "doctype", &mut control);
            output.value.reserve_exact(marker.len());
            let stats = allocation_counter::measure(|| {
                let err =
                    serialize_doctype(&result, &settings, false, false, &mut output).unwrap_err();
                assert_eq!(err.code, "FXSR0002");
            });
            assert_eq!(output.value, marker);
            assert_eq!(stats.bytes_current, 0);
            println!(
                "qualified={qualified} bytes={size} peak={}",
                stats.bytes_max
            );
            peaks.push(stats.bytes_max);
        }
        assert_eq!(peaks[0], peaks[1]);
    }
}

#[test]
fn doctype_prefix_agrees_with_complete_scope() {
    let mut control = InvocationControl::unbounded();
    let output = BudgetedString::new(100, "doctype", &mut control);
    let choices = [
        (None, ""),
        (None, "a"),
        (None, "b"),
        (Some("p"), "a"),
        (Some("p"), "b"),
        (Some("q"), "a"),
    ];
    for a in choices {
        for b in choices {
            for c in choices {
                let bindings = [a, b, c].map(|(prefix, uri)| NamespaceBinding {
                    prefix: prefix.map(str::to_owned),
                    namespace: uri.to_owned(),
                });
                for namespace in [None, Some("a"), Some("b"), Some("missing")] {
                    let name = ExpandedName {
                        namespace: namespace.map(str::to_owned),
                        local: "root".into(),
                    };
                    let (scope, _) = complete_namespace_scope(&name, &bindings, &[]);
                    assert_eq!(
                        doctype_prefix(namespace, &bindings, &output).map_err(|e| e.code),
                        complete_element_prefix(namespace, &scope, &output).map_err(|e| e.code),
                        "{namespace:?} {bindings:?}"
                    );
                }
            }
        }
    }
}

#[test]
fn doctype_prefix_polls_without_consuming_output() {
    use crate::execution_control_experiment::{CancellationToken, WorkDomain, WorkLimits};
    let bindings = [NamespaceBinding {
        prefix: Some("p".into()),
        namespace: "a".into(),
    }];
    let token = CancellationToken::new();
    let mut control = InvocationControl::new(token.clone(), WorkLimits::unbounded());
    let output = BudgetedString::new(100, "doctype", &mut control);
    assert_eq!(
        doctype_prefix(Some("a"), &bindings, &output).unwrap(),
        Some("p")
    );
    token.cancel();
    assert_eq!(
        doctype_prefix(Some("a"), &bindings, &output)
            .unwrap_err()
            .code,
        "FXCT0001"
    );
    assert_eq!(control.consumed(WorkDomain::SerializedByte), 0);
}
