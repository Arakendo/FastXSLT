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
