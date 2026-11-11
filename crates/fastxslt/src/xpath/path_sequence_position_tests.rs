use super::*;

#[test]
fn complete_sequence_numeric_positions_preserve_axis_order_and_location() {
    let parsed = parse_document(
        "memory:source.xml",
        b"<r><a>A<b>B<c>C</c></b></a><a>D<b>E</b></a></r>",
        ParseLimits {
            max_events: 32,
            max_depth: 8,
        },
    )
    .unwrap();
    let document = Document::from_parsed(parsed).unwrap();
    let root = document.document_node();
    for (expression, expected) in [
        ("(r//b)[0]", vec![]),
        ("(r//b)[1]", vec!["BC"]),
        ("(r//b)[2]", vec!["E"]),
        ("(r//b)[99]", vec![]),
        ("(r//missing)[1]", vec![]),
        ("(r//b)[last()]", vec!["E"]),
        ("r//b[1]", vec!["BC", "E"]),
        ("(r//b)[ 002 ]", vec!["E"]),
    ] {
        let path = parse_location_path(expression, location()).unwrap();
        assert_eq!(path.location, location());
        let nodes = evaluate_location_path(&document, root, &path);
        assert_eq!(
            nodes
                .iter()
                .map(|n| document.string_value(*n))
                .collect::<Vec<_>>(),
            expected,
            "{expression}"
        );
    }
    let leaf_path = parse_location_path("r/a/b/c", location()).unwrap();
    let leaf = evaluate_location_path(&document, root, &leaf_path)[0];
    for (expression, expected) in [
        ("(ancestor::*)[1]", "ABCDE"),
        ("ancestor::*[1]", "BC"),
        ("(ancestor::*)[2]", "ABC"),
    ] {
        let path = parse_location_path(expression, location()).unwrap();
        let nodes = evaluate_location_path(&document, leaf, &path);
        assert_eq!(document.string_value(nodes[0]), expected, "{expression}");
    }
    for expression in [
        "(1, 5 * /)[1]",
        "(r//b)[184467440737095516160]",
        "(r//b)[$index]",
        "(r//b)[1][2]",
    ] {
        let failure = parse_location_path(expression, location()).unwrap_err();
        assert!(
            matches!(failure, PathFailure::Unsupported { location: actual, .. } if actual == location())
        );
    }
}
