//! Bounded selected-profile string composition eligibility; shared `XPath` evaluates.
use super::{is_ascii_ncname, source_string_operand, xpath_string_literal};

pub(in super::super) fn source_literal_string_function(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(body) = [
        "contains(",
        "starts-with(",
        "substring-before(",
        "substring-after(",
    ]
    .iter()
    .find_map(|prefix| {
        expression
            .trim()
            .strip_prefix(prefix)
            .and_then(|body| body.strip_suffix(')'))
    }) else {
        return false;
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(body, 2) else {
        return false;
    };
    let [path, operand] = arguments.as_slice() else {
        return false;
    };
    if expression.trim().starts_with("contains(") && bounded_concat_pair(path, operand) {
        return true;
    }
    ((source_string_operand(path)
        || path.trim() == "." && expression.trim().starts_with("contains("))
        && xpath_string_literal(operand).is_some())
        || expression.trim().starts_with("contains(")
            && path.trim().split('/').all(is_ascii_ncname)
            && operand.trim().split('/').all(is_ascii_ncname)
}

fn bounded_concat_pair(left: &str, right: &str) -> bool {
    fn arguments(value: &str, max: usize) -> Option<Vec<&str>> {
        let body = value.trim().strip_prefix("concat(")?.strip_suffix(')')?;
        crate::xpath::static_string_experiment::split_arguments(body, max)
    }
    let Some(left) = arguments(left, 2) else {
        return false;
    };
    let Some(right) = arguments(right, 8) else {
        return false;
    };
    matches!(left.as_slice(), [context, suffix] if context.trim() == "." && xpath_string_literal(suffix).is_some())
        && (2..=8).contains(&right.len())
        && right.iter().all(|s| xpath_string_literal(s).is_some())
}

pub(super) fn root_filtered_concat(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(body) = expression
        .trim()
        .strip_prefix("concat(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(body, 2) else {
        return false;
    };
    let [left, right] = arguments.as_slice() else {
        return false;
    };
    let filtered = |s: &str| {
        s.trim()
            .strip_prefix("/*[@")
            .and_then(|s| s.strip_suffix(']'))
            .and_then(|s| s.split_once('='))
            .is_some_and(|(name, literal)| {
                is_ascii_ncname(name.trim()) && xpath_string_literal(literal).is_some()
            })
    };
    left.trim() == "/*" && filtered(right) || right.trim() == "/*" && filtered(left)
}
