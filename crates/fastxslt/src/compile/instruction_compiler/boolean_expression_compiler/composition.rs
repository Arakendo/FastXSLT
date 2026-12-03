//! Shared Boolean operator recognition and IR assembly; callers own leaf policy.
use super::{BooleanExpression, split_top_level_and, split_top_level_or};

/// Preserve left-to-right compilation and carry caller-owned admission metadata.
/// No leaf fallback, depth limit, error conversion or edition decision lives here.
pub(crate) fn compile<M, E>(
    expression: &str,
    operand: &mut impl FnMut(&str) -> Result<(BooleanExpression, M), E>,
    merge: &impl Fn(M, M) -> M,
) -> Option<Result<(BooleanExpression, M), E>> {
    let (left, right, is_and) = split_top_level_or(expression)
        .map(|(left, right)| (left, Some(right), false))
        .or_else(|| split_top_level_and(expression).map(|(left, right)| (left, Some(right), true)))
        .or_else(|| {
            expression
                .strip_prefix("not(")
                .and_then(|inner| inner.strip_suffix(')'))
                .map(|inner| (inner, None, false))
        })?;
    Some(operand(left).and_then(|(left, left_metadata)| {
        let Some(right) = right else {
            return Ok((BooleanExpression::Not(Box::new(left)), left_metadata));
        };
        operand(right).map(|(right, right_metadata)| {
            let left = Box::new(left);
            let right = Box::new(right);
            let value = if is_and {
                BooleanExpression::And { left, right }
            } else {
                BooleanExpression::Or { left, right }
            };
            (value, merge(left_metadata, right_metadata))
        })
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn composition_preserves_precedence_metadata_and_static_visit_order() {
        let mut visited = Vec::new();
        let (value, count) = compile(
            "a and b or c",
            &mut |s| {
                visited.push(s.to_owned());
                Ok::<_, ()>((BooleanExpression::Constant(false), 1))
            },
            &|a, b| a + b,
        )
        .unwrap()
        .unwrap();
        assert_eq!(visited, ["a and b", "c"]);
        assert_eq!(count, 2);
        assert!(matches!(value, BooleanExpression::Or { .. }));
        let mut visited = Vec::new();
        let result = compile(
            "bad and unvisited",
            &mut |s| {
                visited.push(s.to_owned());
                Err::<(BooleanExpression, ()), _>("original error")
            },
            &|(), ()| (),
        )
        .unwrap();
        assert_eq!(result.unwrap_err(), "original error");
        assert_eq!(visited, ["bad"]);
        let absent = compile::<(), ()>("leaf", &mut |_| panic!("not a composition"), &|(), ()| ());
        assert!(absent.is_none());
    }
}
