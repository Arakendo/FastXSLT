//! Private bounded value eligibility; shared `XPath` owners retain evaluation.
use super::{is_ascii_ncname, template_arguments, xpath_string_literal};

pub(super) fn source_string_predicate(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(body) = ["contains(", "starts-with("].iter().find_map(|prefix| {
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
    path.trim().split('/').all(is_ascii_ncname) && xpath_string_literal(operand).is_some()
}

pub(super) fn substring(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    let Some(body) = expression
        .trim()
        .strip_prefix("substring(")
        .and_then(|s| s.strip_suffix(')'))
    else {
        return false;
    };
    let Some(arguments) = crate::xpath::static_string_experiment::split_arguments(body, 3) else {
        return false;
    };
    (2..=3).contains(&arguments.len())
        && xpath_string_literal(arguments[0]).is_some()
        && arguments[1..].iter().all(|argument| {
            crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(argument)
                .is_some_and(f64::is_finite)
        })
}

pub(super) fn normalize_space(expression: &str) -> bool {
    if expression.len() > 4096 {
        return false;
    }
    if quoted_arguments(expression, "normalize-space", 1, 1).is_some() {
        return true;
    }
    expression
        .trim()
        .strip_prefix("normalize-space(")
        .and_then(|body| body.strip_suffix(')'))
        .is_some_and(|argument| argument.trim().split('/').all(is_ascii_ncname))
}

pub(super) fn concatenation(expression: &str) -> bool {
    quoted_arguments(expression, "concat", 2, 4096).is_some()
}

pub(super) fn string_length(expression: &str) -> bool {
    quoted_arguments(expression, "string-length", 1, 1).is_some()
        || expression.len() <= 4096
            && expression
                .trim()
                .strip_prefix("string-length(")
                .and_then(|body| body.strip_suffix(')'))
                .is_some_and(|argument| argument.trim().split('/').all(is_ascii_ncname))
}

pub(super) fn translate(expression: &str) -> bool {
    quoted_arguments(expression, "translate", 3, 3).is_some()
}

fn quoted_arguments<'a>(
    expression: &'a str,
    name: &str,
    minimum: usize,
    maximum: usize,
) -> Option<Vec<&'a str>> {
    if expression.len() > 4096 {
        return None;
    }
    let body = expression
        .trim()
        .strip_prefix(name)?
        .strip_prefix('(')?
        .strip_suffix(')')?;
    let arguments = crate::xpath::static_string_experiment::split_arguments(body, maximum)?;
    (arguments.len() >= minimum
        && arguments
            .iter()
            .all(|argument| xpath_string_literal(argument).is_some()))
    .then_some(arguments)
}

pub(super) fn literal_comparison_value(expression: &str) -> bool {
    let finite_literal = |value: &str| {
        crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(value)
            .is_some_and(f64::is_finite)
    };
    expression.len() <= 4096
        && ["<=", ">=", "!=", "=", "<", ">"].iter().any(|operator| {
            expression
                .split_once(operator)
                .is_some_and(|(left, right)| {
                    let (left, right) = (left.trim(), right.trim());
                    (finite_literal(left) && finite_literal(right))
                        || (plain_comparison_string(left) && plain_comparison_string(right))
                        || matches!(*operator, "=" | "!=")
                            && ((plain_comparison_string(left)
                                && template_arguments::selected_integer_argument(right))
                                || (template_arguments::selected_integer_argument(left)
                                    && plain_comparison_string(right)))
                })
        })
}

pub(super) fn boolean_comparison_value(expression: &str) -> bool {
    let expression = expression.trim();
    let comparison = expression
        .strip_prefix("not(")
        .and_then(|inner| inner.strip_suffix(')'))
        .unwrap_or(expression);
    expression.len() <= 4096
        && ["!=", "="].iter().any(|operator| {
            comparison
                .split_once(operator)
                .is_some_and(|(left, right)| {
                    matches!(left.trim(), "true()" | "false()")
                        && matches!(right.trim(), "true()" | "false()")
                })
        })
}

fn plain_comparison_string(expression: &str) -> bool {
    xpath_string_literal(expression)
        .is_some_and(|value| !value.contains(['=', '!', '<', '>', '(', ')']))
}

pub(super) fn literal_delimiter_value(expression: &str) -> bool {
    expression.len() <= 4096
        && ["substring-before(", "substring-after("]
            .iter()
            .any(|name| expression.trim().starts_with(name))
        && matches!(
            crate::xpath::static_string_experiment::fold_binary_literal_function(expression),
            Some(crate::xpath::static_string_experiment::StaticStringFunctionValue::String(_))
        )
}

pub(super) fn literal_string_boolean_value(expression: &str) -> bool {
    expression.len() <= 4096
        && ["starts-with(", "contains("]
            .iter()
            .any(|name| expression.trim().starts_with(name))
        && matches!(
            crate::xpath::static_string_experiment::fold_binary_literal_function(expression),
            Some(crate::xpath::static_string_experiment::StaticStringFunctionValue::Boolean(_))
        )
}

pub(super) fn literal_number_value(expression: &str) -> bool {
    expression.len() <= 4096
        && crate::xpath::constant_numeric_experiment::number_function_call(expression).is_some_and(
            |argument| {
                xpath_string_literal(argument).is_some()
                    || template_arguments::selected_integer_argument(argument)
            },
        )
}

pub(super) fn literal_boolean_pair_value(expression: &str) -> bool {
    let literal = |value: &str| {
        let value = value.trim();
        template_arguments::selected_integer_argument(value)
            || (plain_comparison_string(value)
                && !value.contains(" and ")
                && !value.contains(" or "))
    };
    expression.len() <= 4096
        && [" and ", " or "].iter().any(|operator| {
            expression
                .split_once(operator)
                .is_some_and(|(left, right)| literal(left) && literal(right))
        })
}

pub(super) fn mixed_boolean_equality_value(expression: &str) -> bool {
    expression.len() <= 4096
        && ["!=", "="].iter().any(|operator| {
            expression
                .split_once(operator)
                .is_some_and(|(left, right)| {
                    let (left, right) = (left.trim(), right.trim());
                    let boolean = |value| matches!(value, "true()" | "false()");
                    let scalar = |value| {
                        plain_comparison_string(value)
                            || template_arguments::selected_integer_argument(value)
                    };
                    (boolean(left) && scalar(right)) || (scalar(left) && boolean(right))
                })
        })
}

pub(super) fn finite_numeric_value(expression: &str) -> bool {
    expression.len() <= 4096
        && crate::xpath::constant_boolean_experiment::parse_xpath_number_literal(expression)
            .is_some_and(f64::is_finite)
        && crate::xpath::constant_numeric_experiment::fold_xslt10_numeric_literal(expression)
            .is_some()
}

pub(super) fn literal_boolean_value(expression: &str) -> bool {
    let expression = expression.trim();
    expression
        .strip_prefix("boolean(")
        .or_else(|| expression.strip_prefix("not("))
        .and_then(|tail| tail.strip_suffix(')'))
        .is_some_and(|argument| {
            let argument = argument.trim();
            xpath_string_literal(argument).is_some()
                || template_arguments::selected_integer_argument(argument)
        })
}
