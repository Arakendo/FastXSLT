# B33 C03 — Following-sibling allocation before the first controlled visit

Closed after repair and verification, 2026-12-05. Lotus dflt02 in the selected profile first refuses an apply-templates selection of `following-sibling::node()`. The shared XPath implementation already supports this selection. Before admitting it, we measured what an ordinary evaluation does when the invocation has no node visits available.

## Measurement

An isolated release build parsed the fixture and prepared the XDM document, path, context and controls before entering the thread-local allocation measurement. The document had one parent, one attribute and either 64 or 65,536 element children. The probe ran from the first element child and separately from the attribute. It measured allocator-requested bytes during evaluation and dropped the result before leaving the measurement. Peak figures describe live allocations in this scope.

| Context | Parent's children | Peak requested bytes | Zero-visit result | Pre-cancelled result |
| --- | ---: | ---: | --- | --- |
| First child | 64 | 776 | Budget exhausted | Cancelled |
| First child | 65,536 | 786,440 | Budget exhausted | Cancelled |
| Attribute | 64 or 65,536 | 8 | Empty selection | Empty selection |

All eight runs consumed zero visits. The ordinary path first allocates the following siblings into a vector, then the caller charges each candidate. From an attribute, the search for the context in the parent's children cannot succeed. Source inspection establishes that search; the allocation probe does not count iterations.

## Proposed bounded repair

Remove eager suffix materialization from the shared following-sibling step and its existing named-sibling predicate consumer. Preserve document order, predicate focus, early predicate success, attribute/document empty-axis semantics, and the existing budget charges for actual candidates. Make locating the starting sibling responsive to cancellation. Verify exact and one-less budgets, empty contexts, the two-width allocation probe, reuse, and both corpus profiles. Any change to how visits are counted for locating the context requires explicit accounting evidence. Hold the selected dflt02 admission until disposition.

## Release probe observations

```text
sibling-probe width=64 context=first-child precancelled=false outcome=Err(BudgetExhausted { domain: XPathNodeVisit, limit: 0, consumed: 0, attempted: 1 }) consumed=0 peak=776 total=1000 count=6
sibling-probe width=64 context=first-child precancelled=true outcome=Err(Cancelled { domain: XPathNodeVisit }) consumed=0 peak=776 total=1000 count=6
sibling-probe width=64 context=attribute precancelled=false outcome=Ok(0) consumed=0 peak=8 total=8 count=1
sibling-probe width=64 context=attribute precancelled=true outcome=Ok(0) consumed=0 peak=8 total=8 count=1
sibling-probe width=65536 context=first-child precancelled=false outcome=Err(BudgetExhausted { domain: XPathNodeVisit, limit: 0, consumed: 0, attempted: 1 }) consumed=0 peak=786440 total=1048552 count=16
sibling-probe width=65536 context=first-child precancelled=true outcome=Err(Cancelled { domain: XPathNodeVisit }) consumed=0 peak=786440 total=1048552 count=16
sibling-probe width=65536 context=attribute precancelled=false outcome=Ok(0) consumed=0 peak=8 total=8 count=1
sibling-probe width=65536 context=attribute precancelled=true outcome=Ok(0) consumed=0 peak=8 total=8 count=1
```

The probe below runs as a private test module of `xpath::path_experiment` in a copy of the workspace. Use `cargo test --locked --release -p fastxslt --all-features b33_following_sibling_allocation_control_probe -- --nocapture --test-threads=1`.

```rust
// Mount under xpath::path_experiment in an isolated copy of the workspace.
use super::{Document, SourceLocation, evaluate_location_path_controlled, parse_xslt10_location_path};
use crate::execution_control_experiment::{CancellationToken, ControlFailure, InvocationControl, WorkDomain, WorkLimits};
use crate::xml::quick_xml_experiment::{parse_document, ParseLimits};

#[test]
fn b33_following_sibling_allocation_control_probe() {
    let path = parse_xslt10_location_path(
        "following-sibling::node()",
        SourceLocation { resource: "memory:probe.xsl".into(), span: 0..25 },
    ).unwrap();
    for width in [64usize, 65_536] {
        let source = format!("<r a='x'>{}</r>", "<s/>".repeat(width));
        let parsed = parse_document(
            "memory:siblings.xml", source.as_bytes(),
            ParseLimits { max_events: 4 * width + 64, max_depth: 4 },
        ).unwrap();
        let doc = Document::from_parsed(parsed).unwrap();
        let root = doc.children(doc.document_node())[0];
        let first = doc.children(root)[0];
        let attribute = doc.attributes(root)[0];
        assert_eq!(doc.children(root).len(), width);

        for (label, context) in [("first-child", first), ("attribute", attribute)] {
            for cancelled in [false, true] {
                let token = CancellationToken::new();
                if cancelled { token.cancel(); }
                let limits = if cancelled {
                    WorkLimits::unbounded()
                } else {
                    WorkLimits { xpath_node_visits: 0, ..WorkLimits::unbounded() }
                };
                let mut control = InvocationControl::new(token, limits);
                let mut observed = None;
                let allocation = allocation_counter::measure(|| {
                    observed = Some(evaluate_location_path_controlled(&doc, context, &path, &mut control)
                        .map(|nodes| nodes.len()));
                });
                let outcome = observed.unwrap();
                // Record empty-selection control observations without assuming how
                // a future implementation polls cancellation for zero axis members.
                if label == "first-child" {
                    if cancelled {
                        assert!(matches!(outcome, Err(ControlFailure::Cancelled {domain: WorkDomain::XPathNodeVisit})));
                    } else {
                        assert!(matches!(outcome, Err(ControlFailure::BudgetExhausted {domain: WorkDomain::XPathNodeVisit, limit: 0, ..})));
                    }
                } else if let Ok(len) = outcome {
                    assert_eq!(len, 0);
                }
                assert_eq!(allocation.bytes_current, 0);
                println!("sibling-probe width={width} context={label} precancelled={cancelled} outcome={outcome:?} consumed={} peak={} total={} count={}",
                    control.consumed(WorkDomain::XPathNodeVisit), allocation.bytes_max, allocation.bytes_total, allocation.count_total);
            }
        }
    }
}
```

## Repaired result

The ordinary path borrows the visible suffix of the parent's child list. The step and predicate consumers retain their existing charge for each candidate visited. Finding the context checks cancellation at intervals of at most 256 children, without consuming a visit or triggering the worker's first-charge barrier. Attribute and document contexts produce the empty axis without a child-list scan.

With the same isolated release probe, peak requested bytes fell to **8** at both document widths, for zero budget and prior cancellation alike. The first-child errors retained their work domain and zero consumed visits. The attribute context returned an empty selection with a single eight-byte allocation in all four runs. Focused tests cover mixed-kind order, predicates, namespace filtering, exact/short budgets, cancellation and reuse.

```text
sibling-probe width=64 context=first-child precancelled=false outcome=Err(BudgetExhausted { domain: XPathNodeVisit, limit: 0, consumed: 0, attempted: 1 }) consumed=0 peak=8 total=8 count=1
sibling-probe width=64 context=first-child precancelled=true outcome=Err(Cancelled { domain: XPathNodeVisit }) consumed=0 peak=8 total=8 count=1
sibling-probe width=64 context=attribute precancelled=false outcome=Ok(0) consumed=0 peak=8 total=8 count=1
sibling-probe width=64 context=attribute precancelled=true outcome=Ok(0) consumed=0 peak=8 total=8 count=1
sibling-probe width=65536 context=first-child precancelled=false outcome=Err(BudgetExhausted { domain: XPathNodeVisit, limit: 0, consumed: 0, attempted: 1 }) consumed=0 peak=8 total=8 count=1
sibling-probe width=65536 context=first-child precancelled=true outcome=Err(Cancelled { domain: XPathNodeVisit }) consumed=0 peak=8 total=8 count=1
sibling-probe width=65536 context=attribute precancelled=false outcome=Ok(0) consumed=0 peak=8 total=8 count=1
sibling-probe width=65536 context=attribute precancelled=true outcome=Ok(0) consumed=0 peak=8 total=8 count=1
```

Both full corpus reports stayed byte-identical to S8. The focused XPath checks, 2,846 workspace tests and the official WASM build passed. [Selected replay](b33-c03-selected-report-2026-12-05.txt), [ordinary replay](b33-c03-baseline-report-2026-12-05.txt), [run identity](b33-c03-run-identity-2026-12-05.json).
