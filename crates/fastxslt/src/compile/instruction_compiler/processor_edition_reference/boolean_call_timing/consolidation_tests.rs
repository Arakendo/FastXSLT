//! Frozen pre-consolidation parse reference: no production caller.
use super::*;

fn reference_parse(
    expression: &str,
    location: &SourceLocation,
    version: LocalVersion,
    depth: usize,
    static_leaf: &impl Fn(&str) -> Option<BooleanExpression>,
) -> Option<(BooleanExpression, bool)> {
    if depth >= 32 {
        return None;
    }
    let expression = boolean_expression_compiler::strip_enclosing_parentheses(expression.trim());
    for (parts, conjunction) in [
        (
            boolean_expression_compiler::split_top_level_or(expression),
            false,
        ),
        (
            boolean_expression_compiler::split_top_level_and(expression),
            true,
        ),
    ] {
        if let Some((left, right)) = parts {
            let (left, left_call) =
                reference_parse(left, location, version, depth + 1, static_leaf)?;
            let (right, right_call) =
                reference_parse(right, location, version, depth + 1, static_leaf)?;
            let (left, right) = (Box::new(left), Box::new(right));
            return Some((
                if conjunction {
                    BooleanExpression::And { left, right }
                } else {
                    BooleanExpression::Or { left, right }
                },
                left_call || right_call,
            ));
        }
    }
    if matches!(
        version,
        LocalVersion::LegacyNormal | LocalVersion::LegacyForward
    ) && let Some((function, code)) =
        super::super::super::xslt10_static_introspection_compiler::numeric_literal_qname_error(
            expression,
        )
    {
        return Some((
            BooleanExpression::Xslt10DeferredFailure {
                code,
                detail: format!(
                    "{function} argument converts to a string that is not a valid QName"
                ),
                location: location.clone(),
            },
            true,
        ));
    }
    if direct_literal_property_arity_error(expression) {
        return Some((
            BooleanExpression::Xslt10DeferredFailure {
                code: "XPST0017",
                detail: "system-property requires exactly one argument".to_owned(),
                location: location.clone(),
            },
            true,
        ));
    }
    for (name, negate) in [("not(", true), ("boolean(", false)] {
        if let Some(argument) = expression
            .strip_prefix(name)
            .and_then(|s| s.strip_suffix(')'))
        {
            let (value, call) =
                reference_parse(argument, location, version, depth + 1, static_leaf)?;
            return Some((
                if negate {
                    BooleanExpression::Not(Box::new(value))
                } else {
                    value
                },
                call,
            ));
        }
    }
    if let Some(value) = static_leaf(expression) {
        return Some((value, true));
    }
    dynamic_leaf(expression, location, version)
}

#[test]
fn consolidation_matches_frozen_selected_composition() {
    let location = SourceLocation {
        resource: "urn:composition-parity".to_owned(),
        span: 7..29,
    };
    let atoms = [
        "true()",
        "false()",
        "$bound",
        "$missing",
        "a/b",
        "//item",
        "system-property()",
        "element-available(1)",
        "unknown()",
        "static-leaf",
    ];
    let mut expressions: Vec<String> = atoms.iter().map(|s| (*s).to_owned()).collect();
    for left in atoms {
        for right in atoms {
            expressions.push(format!("{left} and {right} or not(false())"));
            expressions.push(format!("not({left} or boolean({right}))"));
        }
    }
    for depth in [30, 31, 32, 33] {
        expressions.push(format!(
            "{}system-property(){}",
            "not(".repeat(depth),
            ")".repeat(depth)
        ));
    }
    for version in [
        LocalVersion::LegacyNormal,
        LocalVersion::LegacyForward,
        LocalVersion::ModernWitness(super::super::DeclaredVersion::Three),
    ] {
        for expression in &expressions {
            let leaf = |s: &str| (s == "static-leaf").then_some(BooleanExpression::Constant(true));
            let expected = reference_parse(expression, &location, version, 0, &leaf);
            let actual = parse(expression, &location, version, 0, &leaf);
            assert_eq!(
                format!("{actual:?}"),
                format!("{expected:?}"),
                "{expression}"
            );
        }
    }
}
